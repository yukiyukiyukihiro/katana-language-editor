"""Virtual source trees and tamper scenarios for frame-builder repairs."""

import contextlib
import json
from pathlib import Path
from unittest.mock import patch

from .controller_images import fixture_members, image


class VirtualFrame:
    def __init__(self, builder):
        self.builder = builder
        self.g = builder.guard()
        self.files, self.reads, self.dumps = {}, [], []
        self.source = builder.ROOT / 'scripts/testing/unit-source.py'
        self.sources = sorted([self.source, builder.ADMISSION])
        self.files[self.source] = b'unit source\n'
        self.json(builder.ADMISSION, dict(schema_version=1, kind='collection_admission',
            review='unit only', files=[dict(path=self.source.relative_to(builder.ROOT).as_posix(),
            sha256=self.g.sha(self.files[self.source]))]))
        self.json(builder.BASE / 'candidate-input-observation.json',
                  dict(candidate_only=True, retained_old='unchanged'))
        self.files[builder.HISTORY] = b'unit historical source17'
        self.files[builder.CORRECTION] = b'unit correction'
        for name in self.g.CONTROLLERS:
            entry = builder.CONTROLLER / name
            self.files.update(fixture_members(entry))
            self.files[builder.BASE / 'retained/controller15' / name] = image(entry)
        self.files[self.g.ENGINE / 'resolver_frame_builder.py'] = b'unit builder'

    def json(self, path, value):
        self.files[path] = json.dumps(value, sort_keys=True).encode()

    def read(self, path, *args):
        path = Path(path)
        self.reads.append(path)
        return self.files[path]

    def safe(self, path, directory=False):
        path = Path(path)
        if directory and path == self.g.OUT.parent:
            return path
        present = any(p.is_relative_to(path) and p != path for p in self.files)
        self.g.require(present if directory else path in self.files, 'virtual input absent')
        return path

    def walk(self, root, **kwargs):
        directories = {root}
        for path in self.files:
            if path.is_relative_to(root):
                directories.update(parent for parent in path.parents if parent.is_relative_to(root))
        for directory in sorted(directories):
            yield (str(directory), sorted(p.name for p in directories
                   if p != directory and p.parent == directory),
                   sorted(p.name for p in self.files if p.parent == directory))

    def iterdir(self, path):
        if path != self.builder.CONTROLLER and path.parent != self.g.ENGINE / 'controller_sections':
            raise AssertionError('unexpected enumeration: ' + str(path))
        return iter(sorted(p for p in self.files if p.parent == path))

    def dump(self, path, value):
        self.g.require(path not in self.files, 'exclusive virtual output')
        self.dumps.append(path)
        self.json(path, value)

    def opened(self):
        stack = contextlib.ExitStack()
        values = ((self.g, 'read', self.read), (self.g, 'safe', self.safe),
                  (self.g, 'dump', self.dump), (self.builder, 'source_files', lambda root: self.sources),
                  (self.builder.os, 'walk', self.walk))
        for target, name, value in values:
            stack.enter_context(patch.object(target, name, value))
        stack.enter_context(patch.object(Path, 'iterdir', lambda path: self.iterdir(path)))
        stack.enter_context(patch.object(self.builder.os.path, 'lexists', return_value=False))
        stack.enter_context(patch.object(Path, 'mkdir', side_effect=AssertionError('attempt mkdir forbidden')))
        return stack


def mutate_parent_case(frame, case):
    builder = frame.builder
    if case == 'extra-controller':
        frame.files[builder.CONTROLLER / 'sixteenth.py'] = b'extra'
    elif case == 'extra-sdk':
        frame.files[frame.g.ENGINE / 'unreviewed.py'] = b'extra'
    elif case == 'extra-artifact':
        frame.files[builder.BASE / 'unreviewed.data'] = b'extra'
    elif case == 'missing-sdk':
        del frame.files[frame.g.ENGINE / 'resolver_frame_builder.py']
    elif case == 'missing-artifact':
        del frame.files[builder.BASE / 'retained/controller15' / frame.g.CONTROLLERS[0]]
    else:
        target = {'modified-sdk': frame.g.ENGINE / 'resolver_frame_builder.py',
                  'modified-artifact': builder.BASE / 'retained/controller15' / frame.g.CONTROLLERS[0],
                  'current-manifest': builder.CURRENT_SOURCE, 'current-source': frame.source}[case]
        frame.files[target] += b'changed'


def check_fresh_manifest(self, B):
    old = B.BASE.parent / 'dependency-resolver-actual-adoption-20261024/EXPECTED-SOURCE-469-FORMATTED.json'
    self.assertNotIn(old, self.frame.files)
    self.seal()
    manifest = self.g.load(B.CURRENT_SOURCE)
    self.assertNotIn(old, self.frame.reads)
    self.assertEqual(manifest['files'], {p.relative_to(B.ROOT).as_posix(): self.g.sha(self.frame.files[p])
                                       for p in self.frame.sources})
    self.assertEqual(manifest['collection_admission'], self.g.descriptor(B.ADMISSION))
    self.assertEqual(manifest['input_snapshot'], self.g.descriptor(B.BASE / 'candidate-input-observation.json'))
    self.assertNotIn(B.CURRENT_SOURCE.relative_to(B.ROOT).as_posix(), manifest['files'])
    self.assertNotIn('SOURCE469', vars(B))


def check_rebound(self, B):
    self.seal()
    manifest = self.g.load(B.CURRENT_SOURCE)
    manifest['files'][self.frame.source.relative_to(B.ROOT).as_posix()] = '0' * 64
    self.frame.json(B.CURRENT_SOURCE, manifest)
    pins = self.g.load(B.BASE / 'PIN-MANIFEST.json')
    pins['candidate_artifacts'][B.CURRENT_SOURCE.relative_to(B.ROOT).as_posix()] = self.g.sha(self.frame.files[B.CURRENT_SOURCE])
    self.frame.json(B.BASE / 'PIN-MANIFEST.json', pins)
    with self.assertRaisesRegex(ValueError, 'current source manifest drift'):
        B.verify_pins(self.g)
