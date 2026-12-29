"""Review-schema input generation and the in-memory parent scenario."""

import json
from pathlib import Path

from .controller_images import fixture_members, image


def review_read(case, path, *args):
    return case.virtual[str(path)]


def review_desc(case, path):
    return dict(path=str(path), sha256=case.g.sha(review_read(case, path)))


def review_receipt(case, value):
    case.g.keys(value, ('path', 'sha256'))
    raw = review_read(case, value['path'])
    case.g.require(case.g.sha(raw) == value['sha256'], 'unit descriptor changed')
    return raw


def review_put(case, path, raw):
    case.virtual[path] = raw
    return review_desc(case, path)


def review_put_json(case, path, value):
    return review_put(case, path, json.dumps(value).encode())


def review_git_inventory(case, old_lock):
    case.assertEqual(old_lock, case.old)
    return case.git


def review_git_raw(case, *args):
    if args == ('rev-parse', 'HEAD'):
        return (case.head + '\n').encode()
    if args == ('symbolic-ref', '--short', 'HEAD'):
        return b'release/v0.1.0\n'
    raise AssertionError(args)


def configure_review(case, module_file, loaded, initial_inputs, patch):
    case.g = loaded.guard()
    g = case.g
    case.virtual = {}
    initial = initial_inputs(module_file, loaded)
    case.real_source = initial['guard']
    case.history = initial['history']
    case.old = initial['old']
    case.official = initial['official']
    case.old_manifests = initial['manifests']
    case.required = {str(g.OUT / 'controller' / n) for n in g.CONTROLLERS}
    case.required.add(str(g.ENGINE / 'msrv_capture_io.py'))
    case.git = {'/unit-cache/file': 'a' * 64}
    case.head = '0' * 40
    values = dict(read=lambda path, *args: review_read(case, path, *args),
                  receipt=lambda value: review_receipt(case, value),
                  descriptor=lambda path: review_desc(case, path),
                  load=lambda p: g.decode(review_read(case, p)),
                  mandatory_files=lambda copied=False: {Path(p) for p in case.required},
                  git_inventory=lambda old: review_git_inventory(case, old),
                  require_cached_git=lambda raw: None,
                  git_raw=lambda *args: review_git_raw(case, *args), registry_base=lambda: None,
                  verify_runtime_tools=lambda tools: None)
    for name, value in values.items():
        context = patch.object(g, name, value)
        context.start()
        case.addCleanup(context.stop)
    case.virtual[str(loaded.HISTORY)] = json.dumps(case.history).encode()
    case.old_desc = review_put(case, '/unit/old.lock', case.old)
    history_manifests = {n: digest for n, digest in case.history['files'].items()
                         if n.endswith('Cargo.toml')}
    inventory = review_put_json(case, '/unit/old-inventory.json',
                                loaded.old_inventory(g, case.old, history_manifests))
    status = review_put(case, '/unit/status.nul', b' M Cargo.toml\0')
    case.obs = review_put_json(case, '/unit/observation.json',
                               loaded.parent_observation(g, case.head, 'release/v0.1.0',
                                                         inventory, status))
    manifests = {n: review_put(case, '/unit/old/' + n, case.old_manifests[n]) for n in g.MANIFESTS}
    implementation = {p: g.sha(b'unit implementation') for p in case.required}
    for path in implementation:
        case.virtual[path] = b'unit implementation'
    binaries = {n: review_put(case, '/unit/bin/' + n, b'unit binary')
                for n in ('cargo', 'rustc', 'python')}
    runtime = {n: review_put(case, '/unit/runtime/' + n, b'unit runtime') for n in g.RUNTIME_TOOLS}
    official = {n: review_put(case, '/unit/official/' + n, raw) for n, raw in case.official.items()}
    git = review_put_json(case, '/unit/git.json', case.git)
    case.review = loaded.review_value(g, case.obs, case.old_desc, manifests, implementation,
                                     binaries, official, runtime, git)


def prepare_parent_inputs(case, base, loaded):
    g = case.g
    for path in case.required:
        del case.virtual[path]
    retained = {'Cargo.lock': case.old_desc}
    for name in case.history['files']:
        if name.endswith('Cargo.toml'):
            raw = (base / 'retained/old' / name).read_bytes()
            retained[name] = review_put(case, '/unit/retained/' + name, raw)
            case.virtual[str(g.ROOT / name)] = raw
    for name in g.MANIFESTS:
        case.virtual[str(g.ROOT / name)] = (base / 'retained/manifest-candidates' / name).read_bytes()
    case.virtual[str(g.ROOT / 'Cargo.lock')] = case.old
    for name in g.CONTROLLERS:
        entry = loaded.CONTROLLER / name
        for path, content in fixture_members(entry):
            case.virtual[str(path)] = content
        case.virtual[str(base / 'retained/controller15' / name)] = image(entry)
    case.virtual[str(loaded.CURRENT_SOURCE)] = b'{}'
    case.virtual[str(loaded.CORRECTION)] = b'unit correction'
    case.virtual[str(Path(loaded.__file__))] = b'unit builder'
    review_put_json(case, str(base / 'PIN-MANIFEST.json'), dict(candidate_artifacts={
        str(Path(loaded.__file__).relative_to(loaded.ROOT)): g.sha(b'unit builder')}))
    observed = dict(retained_old=retained, official_records=case.review['official_records'])
    binaries = {name: review_put(case, str(path), b'unit binary') for name, path in
                dict(cargo=g.TOOLCHAIN / 'cargo', rustc=g.TOOLCHAIN / 'rustc',
                     python=g.PYTHON).items()}
    state = dict(head=(case.head + '\n').encode().hex(),
                 branch=b'refs/heads/release/v0.1.0\n'.hex(), stashes='', index='', refs='')
    return observed, binaries, state


def parent_patch_values(case, loaded, observed, binaries, state):
    g = case.g

    def write(path, raw):
        case.assertTrue(str(path) not in case.virtual, 'exclusive virtual write: ' + str(path))
        return review_put(case, str(path), raw)

    def mandatory(copied=True):
        paths = {g.OUT / 'controller' / name for name in g.CONTROLLERS}
        if copied:
            paths.update(g.FRAME / 'controller' / name for name in g.CONTROLLERS)
        return paths

    def git_raw(*args):
        if args == ('status', '--porcelain=v1', '-z'):
            return b' M Cargo.toml\0'
        return review_git_raw(case, *args)

    def universe():
        return {str(g.ROOT / n): dict(kind='file', sha256=g.sha(review_read(case, g.ROOT / n)))
                for n in g.MANIFESTS}

    def virtual_lexists(path):
        candidate = str(path)
        return candidate in case.virtual or any(
            Path(candidate) in Path(name).parents for name in case.virtual)

    values = ((g, 'write', write), (g, 'safe', lambda *a: None),
              (g, 'mandatory_files', mandatory), (g, 'git_raw', git_raw),
              (g, 'source_universe', universe), (g, 'git_state', lambda: state),
              (g, 'absent_configs', lambda: []),
              (loaded, 'verify_pins', lambda guard: observed),
              (loaded, 'capacity', lambda guard: None),
              (loaded, 'tools', lambda guard: (binaries, case.review['runtime_tools'])),
              (loaded, 'foreign_gate', lambda guard: {'unit_only': True}),
              (loaded.os, 'getpriority', lambda *a: 19),
              (loaded.os.path, 'lexists', virtual_lexists))
    return values, virtual_lexists
