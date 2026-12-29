"""全入力の封印と作成直前の再照合。"""

import os
from pathlib import Path

from .resolver_frame_builder_candidate import utc
from .prefixedsupport.controller_images import image
from .resolver_frame_builder_parent import (
    ADMISSION, BASE, CONTROLLER, CORRECTION, CURRENT_SOURCE, HISTORY, ROOT,
)
from .resolver_frame_builder_runtime import no_attempt


def controller_inventory(g):
    g.safe(CONTROLLER, True)
    g.require({path.name for path in CONTROLLER.iterdir()} == set(g.CONTROLLERS),
              'physical controller inventory must be exact15')


def sealed_paths(g):
    paths = set()
    for root in (BASE, g.ENGINE):
        g.safe(root, True)
        for directory, directories, names in os.walk(root, followlinks=False,
                                                    onerror=lambda error: fail_walk(error)):
            for name in directories:
                g.safe(Path(directory) / name, True)
            for name in names:
                paths.add(g.safe(Path(directory) / name))
                g.require(len(paths) <= 100000, 'sealed path count cap')
    return paths - {BASE / 'PIN-MANIFEST.json'}


def fail_walk(error):
    raise error


def current_source(g, source_files):
    files = {path.relative_to(ROOT).as_posix(): g.sha(g.read(path)) for path in source_files(ROOT)}
    admission = g.load(ADMISSION)
    g.keys(admission, ('schema_version', 'kind', 'files', 'review'))
    g.require(admission['schema_version'] == 1 and admission['kind'] == 'collection_admission',
              'current admission schema')
    expected = [dict(path=name, sha256=digest) for name, digest in files.items()
                if name != ADMISSION.relative_to(ROOT).as_posix()]
    g.require(admission['files'] == expected, 'current admission/source closure differs')
    descriptor = g.descriptor(ADMISSION)
    g.require(descriptor['sha256'] == files[ADMISSION.relative_to(ROOT).as_posix()],
              'admission changed during source observation')
    return dict(schema='kle-resolver-current-source-v1', files=files,
                collection_admission=descriptor,
                input_snapshot=g.descriptor(BASE / 'candidate-input-observation.json'))


def verify_pins(g, source_files):
    controller_inventory(g)
    pins = g.load(BASE / 'PIN-MANIFEST.json')
    paths = {path.relative_to(ROOT).as_posix() for path in sealed_paths(g)}
    g.require(paths == set(pins['candidate_artifacts']), 'sealed SDK/artifact path set differs')
    g.require(set(pins['installed_controllers']) == set(g.CONTROLLERS), 'pinned controllers must be exact15')
    for path, expected in pins['candidate_artifacts'].items():
        g.require(g.sha(g.read(ROOT / path)) == expected, 'candidate artifact drift: ' + path)
    for name in g.CONTROLLERS:
        expected = pins['installed_controllers'][name]
        g.require(g.sha(image(CONTROLLER / name, read=g.read)) == expected
                  == g.sha(g.read(BASE / 'retained/controller15' / name)), 'installed controller drift: ' + name)
    g.require(g.descriptor(CORRECTION) == pins['parent_correction'], 'parent correction changed')
    g.require(g.descriptor(HISTORY) == pins['historical_before'], 'historical old-input observation changed')
    g.require(g.load(CURRENT_SOURCE) == current_source(g, source_files), 'current source manifest drift')
    return g.load(BASE / 'candidate-input-observation.json')


def seal_candidate(g, source_files):
    no_attempt(g)
    controller_inventory(g)
    # manifest自身はtmp内でsource閉包の外。pinは最後に書き、循環を作らない。
    g.dump(CURRENT_SOURCE, current_source(g, source_files))
    paths = sealed_paths(g)
    g.dump(BASE / 'PIN-MANIFEST.json', dict(schema='kle-resolver-frame-builder-pins-v1',
        observed_at=utc(), candidate_only=True, whole_source_frozen=False,
        candidate_artifacts={str(path.relative_to(ROOT)): g.sha(g.read(path)) for path in sorted(paths)},
        installed_controllers={name: g.sha(image(CONTROLLER / name, read=g.read)) for name in g.CONTROLLERS},
        parent_correction=g.descriptor(CORRECTION), historical_before=g.descriptor(HISTORY)))
