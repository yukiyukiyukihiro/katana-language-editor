"""ALL3 virtual-boundary regressions; never prepare a real attempt or cache."""

import ast
import contextlib
import json
from pathlib import Path
import unittest
from unittest.mock import patch

from . import test_frame_builder as original
from .prefixedsupport.frame_builder_fixtures import initial_inputs

B = original.B


class VirtualFrame:
    def __init__(self):
        self.g = B.guard()
        self.files = {}
        self.reads = []
        self.dumps = []
        self.source = B.ROOT / 'scripts/testing/unit-source.py'
        self.sources = sorted([self.source, B.ADMISSION])
        self.files[self.source] = b'unit source\n'
        self.json(B.ADMISSION, dict(schema_version=1, kind='collection_admission', review='unit only',
            files=[dict(path=self.source.relative_to(B.ROOT).as_posix(), sha256=self.g.sha(self.files[self.source]))]))
        self.json(B.BASE / 'candidate-input-observation.json', dict(candidate_only=True, retained_old='unchanged'))
        self.files[B.HISTORY] = b'unit historical source17'
        self.files[B.CORRECTION] = b'unit correction'
        for name in self.g.CONTROLLERS:
            raw = ('unit controller ' + name).encode()
            self.files[B.CONTROLLER / name] = raw
            self.files[B.BASE / 'retained/controller15' / name] = raw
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
        self.g.require(any(p.is_relative_to(path) and p != path for p in self.files) if directory
                       else path in self.files, 'virtual input absent')
        return path

    def walk(self, root, **kwargs):
        directories = {root}
        for path in self.files:
            if path.is_relative_to(root):
                directories.update(parent for parent in path.parents if parent.is_relative_to(root))
        for directory in sorted(directories):
            yield str(directory), sorted(p.name for p in directories if p != directory and p.parent == directory), \
                sorted(p.name for p in self.files if p.parent == directory)

    def iterdir(self, path):
        if path != B.CONTROLLER:
            raise AssertionError('unexpected enumeration: ' + str(path))
        return iter(sorted(p for p in self.files if p.parent == path))

    def dump(self, path, value):
        self.g.require(path not in self.files, 'exclusive virtual output')
        self.dumps.append(path)
        self.json(path, value)

    def opened(self):
        stack = contextlib.ExitStack()
        for target, name, value in ((self.g, 'read', self.read), (self.g, 'safe', self.safe),
                (self.g, 'dump', self.dump), (B, 'source_files', lambda root: self.sources),
                (B.os, 'walk', self.walk)):
            stack.enter_context(patch.object(target, name, value))
        frame = self
        stack.enter_context(patch.object(Path, 'iterdir', lambda path: frame.iterdir(path)))
        stack.enter_context(patch.object(B.os.path, 'lexists', return_value=False))
        stack.enter_context(patch.object(Path, 'mkdir', side_effect=AssertionError('attempt mkdir forbidden')))
        return stack


class PortableInitialInputs(unittest.TestCase):
    def test_original_schema_setup_never_calls_initial_strict_read_or_load(self):
        guard = B.guard()
        case = original.ReviewSchema('test_real_validate_review_accepts_complete_schema')
        with patch.object(B, 'guard', return_value=guard), \
                patch.object(guard, 'read', side_effect=AssertionError('initial strict reader reached')), \
                patch.object(guard, 'load', side_effect=AssertionError('initial strict loader reached')):
            try:
                case.setUp()
                case.test_real_validate_review_accepts_complete_schema()
            finally:
                case.doCleanups()
        self.assertEqual(case.history['files']['Cargo.toml'], original.initial_inputs(original.__file__, B)['history']['files']['Cargo.toml'])

    def test_initial_fixture_tamper_rejected_by_sha_authentication(self):
        with patch.object(Path, 'read_bytes', autospec=True, side_effect=lambda path: b'tampered'):
            with self.assertRaises(ValueError):
                initial_inputs(original.__file__, B)

    def test_setup_and_initial_reader_have_no_posix_attribute_dependency(self):
        for raw in (Path(original.__file__).read_bytes(),
                    Path(__file__).with_name('prefixedsupport').joinpath('frame_builder_fixtures.py').read_bytes()):
            tree = ast.parse(raw)
            node = next(n for n in ast.walk(tree) if isinstance(n, ast.FunctionDef)
                        and n.name == ('setUp' if raw == Path(original.__file__).read_bytes() else 'initial_inputs'))
            attributes = {n.attr for n in ast.walk(node) if isinstance(n, ast.Attribute)}
            self.assertFalse({'O_NOFOLLOW', 'O_NONBLOCK', 'getpriority', 'PRIO_PROCESS', 'statvfs'} & attributes)
            self.assertFalse({'read', 'load'} & {n.func.attr for n in ast.walk(node)
                if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute)
                and isinstance(n.func.value, ast.Name) and n.func.value.id == 'g'})


class ClosedWorldAndSource(unittest.TestCase):
    def setUp(self):
        self.frame = VirtualFrame()
        self.frame_context = self.frame.opened()
        self.addCleanup(self.frame_context.close)
        self.g = self.frame.g

    def seal(self):
        B.seal_candidate(self.g)
        return B.verify_pins(self.g)

    def test_seal_verify_exact15_and_only_pin_manifest_excluded(self):
        self.seal()
        pins = self.g.load(B.BASE / 'PIN-MANIFEST.json')
        expected = {p.relative_to(B.ROOT).as_posix() for p in self.frame.files
                    if p.is_relative_to(B.BASE) or p.is_relative_to(self.g.ENGINE)}
        expected.remove((B.BASE / 'PIN-MANIFEST.json').relative_to(B.ROOT).as_posix())
        self.assertEqual(set(pins['candidate_artifacts']), expected)
        self.assertEqual(set(pins['installed_controllers']), set(self.g.CONTROLLERS))
        self.assertIn(B.CURRENT_SOURCE.relative_to(B.ROOT).as_posix(), expected)

    def test_extra_controller_before_seal_rejected_without_output(self):
        self.frame.files[B.CONTROLLER / 'sixteenth.py'] = b'unit extra'
        with self.assertRaisesRegex(ValueError, 'exact15'):
            B.seal_candidate(self.g)
        self.assertEqual(self.frame.dumps, [])

    def test_extra_controller_after_seal_rejected(self):
        self.seal()
        self.frame.files[B.CONTROLLER / 'sixteenth.py'] = b'unit extra'
        with self.assertRaisesRegex(ValueError, 'exact15'):
            B.verify_pins(self.g)

    def test_missing_controller_at_seal_rejected(self):
        del self.frame.files[B.CONTROLLER / self.g.CONTROLLERS[0]]
        with self.assertRaisesRegex(ValueError, 'exact15'):
            B.seal_candidate(self.g)

    def test_added_sdk_file_after_seal_rejected(self):
        self.seal()
        self.frame.files[self.g.ENGINE / 'unreviewed.py'] = b'unit addition'
        with self.assertRaisesRegex(ValueError, 'path set differs'):
            B.verify_pins(self.g)

    def test_missing_sdk_file_after_seal_rejected(self):
        self.seal()
        del self.frame.files[self.g.ENGINE / 'resolver_frame_builder.py']
        with self.assertRaisesRegex(ValueError, 'path set differs'):
            B.verify_pins(self.g)

    def test_missing_controller_after_seal_rejected(self):
        self.seal()
        del self.frame.files[B.CONTROLLER / self.g.CONTROLLERS[0]]
        with self.assertRaisesRegex(ValueError, 'exact15'):
            B.verify_pins(self.g)

    def test_added_artifact_after_seal_rejected(self):
        self.seal()
        self.frame.files[B.BASE / 'unreviewed.data'] = b'unit addition'
        with self.assertRaisesRegex(ValueError, 'path set differs'):
            B.verify_pins(self.g)

    def test_added_bytecode_is_not_silently_excluded(self):
        self.seal()
        self.frame.files[self.g.ENGINE / '__pycache__/unreviewed.pyc'] = b'unit bytecode'
        with self.assertRaisesRegex(ValueError, 'path set differs'):
            B.verify_pins(self.g)

    def test_missing_artifact_after_seal_rejected(self):
        self.seal()
        del self.frame.files[B.BASE / 'retained/controller15' / self.g.CONTROLLERS[0]]
        with self.assertRaisesRegex(ValueError, 'path set differs'):
            B.verify_pins(self.g)

    def test_modified_sdk_after_seal_rejected(self):
        self.seal()
        self.frame.files[self.g.ENGINE / 'resolver_frame_builder.py'] += b'changed'
        with self.assertRaisesRegex(ValueError, 'artifact drift'):
            B.verify_pins(self.g)

    def test_modified_artifact_after_seal_rejected(self):
        self.seal()
        self.frame.files[B.BASE / 'retained/controller15' / self.g.CONTROLLERS[0]] += b'changed'
        with self.assertRaisesRegex(ValueError, 'artifact drift'):
            B.verify_pins(self.g)

    def test_old469_absent_current_manifest_is_fresh_and_non_circular(self):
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

    def test_current_manifest_tamper_rejected(self):
        self.seal()
        self.frame.files[B.CURRENT_SOURCE] += b' '
        with self.assertRaisesRegex(ValueError, 'artifact drift'):
            B.verify_pins(self.g)

    def test_rebound_current_manifest_still_requires_actual_source_match(self):
        self.seal()
        manifest = self.g.load(B.CURRENT_SOURCE)
        manifest['files'][self.frame.source.relative_to(B.ROOT).as_posix()] = '0' * 64
        self.frame.json(B.CURRENT_SOURCE, manifest)
        pins = self.g.load(B.BASE / 'PIN-MANIFEST.json')
        pins['candidate_artifacts'][B.CURRENT_SOURCE.relative_to(B.ROOT).as_posix()] = self.g.sha(self.frame.files[B.CURRENT_SOURCE])
        self.frame.json(B.BASE / 'PIN-MANIFEST.json', pins)
        with self.assertRaisesRegex(ValueError, 'current source manifest drift'):
            B.verify_pins(self.g)

    def test_input_snapshot_tamper_rejected(self):
        self.seal()
        self.frame.files[B.BASE / 'candidate-input-observation.json'] += b' '
        with self.assertRaisesRegex(ValueError, 'artifact drift'):
            B.verify_pins(self.g)

    def test_current_source_tamper_rejected(self):
        self.seal()
        self.frame.files[self.frame.source] += b'changed'
        with self.assertRaisesRegex(ValueError, 'admission/source closure differs'):
            B.verify_pins(self.g)

    def test_current_admission_tamper_rejected_even_when_source_is_rebound(self):
        self.seal()
        admission = self.g.load(B.ADMISSION)
        admission['review'] = 'different snapshot'
        self.frame.json(B.ADMISSION, admission)
        with self.assertRaisesRegex(ValueError, 'current source manifest drift'):
            B.verify_pins(self.g)

    def test_mismatched_admission_refused_at_seal(self):
        self.frame.files[self.frame.source] += b'changed'
        with self.assertRaisesRegex(ValueError, 'admission/source closure differs'):
            B.seal_candidate(self.g)
        self.assertEqual(self.frame.dumps, [])

    def test_verification_precedes_attempt_mkdir_in_parent(self):
        tree = ast.parse(Path(B.__file__).read_bytes())
        node = next(n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == 'prepare_parent')
        verified = min(n.lineno for n in ast.walk(node) if isinstance(n, ast.Call)
                       and isinstance(n.func, ast.Name) and n.func.id == 'verify_pins')
        mkdir = min(n.lineno for n in ast.walk(node) if isinstance(n, ast.Call)
                    and isinstance(n.func, ast.Attribute) and n.func.attr == 'mkdir')
        self.assertLess(verified, mkdir)


class ParentBeforeAttempt(unittest.TestCase):
    def test_current_source_tamper_refuses_parent_before_any_mkdir(self):
        for case in ('extra-controller', 'extra-sdk', 'extra-artifact', 'missing-sdk', 'missing-artifact',
                     'modified-sdk', 'modified-artifact', 'current-manifest', 'current-source'):
            with self.subTest(case=case):
                frame = VirtualFrame()
                with frame.opened():
                    B.seal_candidate(frame.g)
                    if case == 'extra-controller':
                        frame.files[B.CONTROLLER / 'sixteenth.py'] = b'extra'
                    elif case == 'extra-sdk':
                        frame.files[frame.g.ENGINE / 'unreviewed.py'] = b'extra'
                    elif case == 'extra-artifact':
                        frame.files[B.BASE / 'unreviewed.data'] = b'extra'
                    elif case == 'missing-sdk':
                        del frame.files[frame.g.ENGINE / 'resolver_frame_builder.py']
                    elif case == 'missing-artifact':
                        del frame.files[B.BASE / 'retained/controller15' / frame.g.CONTROLLERS[0]]
                    else:
                        target = {'modified-sdk': frame.g.ENGINE / 'resolver_frame_builder.py',
                                  'modified-artifact': B.BASE / 'retained/controller15' / frame.g.CONTROLLERS[0],
                                  'current-manifest': B.CURRENT_SOURCE, 'current-source': frame.source}[case]
                        frame.files[target] += b'changed'
                    with self.assertRaises(ValueError):
                        B.prepare_parent(frame.g, True)


if __name__ == '__main__':
    unittest.main(verbosity=2)
