#!/usr/bin/env python3
"""Candidate HOST preparation only. Parent-only prepare never launches Cargo."""

import argparse
import ast
import datetime
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys

from .prefixedsupport.normal_entry_fixtures import authenticated_guard
from runner_platform.sources import source_files

ROOT = Path(__file__).resolve().parents[3]
BASE = ROOT / 'tmp/acceptance/resolver-frame-builder-v1'
CONTROLLER = ROOT / 'scripts/testing/git_object_sdk/controller'
GUARD = CONTROLLER / 'resolver_guard.py'
CORRECTION = BASE.parent / 'dependency-resolver-next-preparation-20261024/PARENT-CORRECTION.md'
HISTORY = BASE.parent / 'gix-087-migration-evaluation-20261024/source-before.json'
OFFICIAL = {
    'katana-ui-core': BASE.parent / 'dependency-latest-audit-20261023/raw/20261023T145634Z-katana-ui-core.index.jsonl',
    **{name: BASE.parent / ('gix-087-migration-evaluation-20261024/registry/' + name + '.index.jsonl')
       for name in ('gix-odb', 'gix-pack', 'gix-zlib')},
}
CURRENT_SOURCE = BASE / 'CURRENT-SOURCE.json'
ADMISSION = ROOT / 'scripts/testing/runner_platform/collection-admission.json'
EDITS = {'Cargo.toml': (b'version = "=0.4.3"', b'version = "=0.4.4"'),
         'tools/katana-parity-check/Cargo.toml': (b'version = "=0.86.0"', b'version = "=0.87.0"')}


def guard():
    module = authenticated_guard(GUARD, '5c11d31a88adf92689255c865f7abe184040618974e6feae94e99df4a2dfe482')
    module.require(module.ROOT == ROOT and module.SOURCE_BEFORE == HISTORY, 'fixed repository/history')
    return module


def schema_keys(source, function, parameter):
    node = next(n for n in ast.parse(source).body if isinstance(n, ast.FunctionDef) and n.name == function)
    return next(ast.literal_eval(n.args[1]) for n in ast.walk(node)
                if isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id == 'keys'
                and isinstance(n.args[0], ast.Name) and n.args[0].id == parameter)


def utc():
    return datetime.datetime.now(datetime.timezone.utc).isoformat().replace('+00:00', 'Z')


def no_attempt(g):
    g.require(not os.path.lexists(g.OUT), 'fixed attempt already exists; do not reuse, clear, rename or retry')
    g.safe(g.OUT.parent, True)


class Store:
    def __init__(self, g, root, retained_equal=False):
        self.g, self.root, self.written = g, root, 0
        self.retained_equal = retained_equal
        g.safe(root, True)

    def put(self, relative, raw):
        path = self.root / relative
        self.g.require(not Path(relative).is_absolute() and '..' not in Path(relative).parts,
                       'output traversal')
        if self.retained_equal and relative.startswith('retained/') and os.path.lexists(path):
            self.g.require(self.g.read(path) == raw, 'retained candidate bytes changed')
            return self.g.descriptor(path)
        self.written += len(raw)
        self.g.require(self.written <= 6 * 1024 ** 3, 'own output growth exceeds 6GiB')
        capacity(self.g)
        path.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
        return self.g.write(path, raw)

    def dump(self, relative, value):
        return self.put(relative, json.dumps(value, sort_keys=True, indent=2, allow_nan=False).encode() + b'\n')


def capacity(g):
    info = os.statvfs(ROOT)
    g.require(info.f_bavail * info.f_frsize >= 12 * 1024 ** 3, 'free space below 12GiB')


def tools(g):
    result = {name: g.descriptor(path) for name, path in
              dict(cargo=g.TOOLCHAIN / 'cargo', rustc=g.TOOLCHAIN / 'rustc', python=g.PYTHON).items()}
    runtime = {}
    for name in sorted(g.RUNTIME_TOOLS):
        path = shutil.which(name)
        g.require(path is not None, 'missing runtime tool: ' + name)
        runtime[name] = g.descriptor(Path(path).resolve())
    g.verify_runtime_tools(runtime)
    return result, runtime


def old_inventory(g, raw, manifests):
    packages = g.package_map(raw)
    g.require(g.sha(raw) == g.OLD_LOCK and len(packages) == 724, 'old724 lock binding')
    return dict(schema='kle-resolver-old-input-inventory-v1', lock_sha256=g.OLD_LOCK,
                package_count=len(packages), packages=[packages[k] for k in sorted(packages)],
                historical_manifest17=manifests)


def parent_observation(g, head, branch, inventory, status):
    return dict(schema='kle-dependency-before-observation-v1',
                observation_kind='parent_assistant_tool_observation', recorded=True, observed_at=utc(),
                repo=str(g.ROOT), head=head, branch=branch, old_lock_sha256=g.OLD_LOCK,
                old_lock_package_count=724, old_inventory=inventory, git_status=status,
                historical_before_observation=g.descriptor(g.SOURCE_BEFORE))


def review_value(g, observation, old, old_manifests, implementation, binaries, official, runtime, git):
    packages = g.package_map(g.receipt(old))
    return dict(schema='kle-dependency-resolver-review-v1', repo=str(g.ROOT), release='0.1.0',
                parent_observation=observation, old_before=old, old_manifests=old_manifests,
                manifest_after=g.MANIFESTS, implementation_files=implementation, tool_binaries=binaries,
                official_records=official, replacements=[dict(name=name, before_version=previous,
                    after_version=requested, source=g.REGISTRY_SOURCE,
                    before_checksum=packages[(name, previous, g.REGISTRY_SOURCE)]['checksum'],
                    after_checksum=checksum) for name, (previous, requested, checksum) in g.KNOWN.items()],
                fixed_target=g.TRIPLE, runtime_tools=runtime, git_source_inventory=git)


def capture_candidate(g):
    no_attempt(g)
    # source配置と出力先を分離し、過去artifactの上書きも拒否する。
    BASE.mkdir(mode=0o700)
    store = Store(g, BASE, retained_equal=True)
    history = g.load(HISTORY)
    manifests = {n: digest for n, digest in history['files'].items() if n.endswith('Cargo.toml')}
    g.require(len(manifests) == 17, 'historical source17')
    receipts = {}
    for name, expected in {'Cargo.lock': g.OLD_LOCK, **manifests}.items():
        raw = g.read(ROOT / name)
        g.require(g.sha(raw) == expected, 'historical bytes no longer available: ' + name)
        receipts[name] = store.put('retained/old/' + name, raw)
    controllers = {}
    for name in g.CONTROLLERS:
        controllers[name] = store.put('retained/controller15/' + name, g.read(CONTROLLER / name))
    official = {name: store.put('retained/official/' + name + '.jsonl', g.read(path))
                for name, path in OFFICIAL.items()}
    candidate = {}
    for name, (before, after) in EDITS.items():
        raw = g.receipt(receipts[name])
        g.require(raw.count(before) == 1, 'manifest edit not unique')
        proposed = raw.replace(before, after)
        g.require(g.sha(proposed) == g.MANIFESTS[name], 'candidate differs from reviewed manifest')
        candidate[name] = store.put('retained/manifest-candidates/' + name, proposed)
    binary, runtime = tools(g)
    git = probe(lambda: g.git_inventory(g.receipt(receipts['Cargo.lock'])))
    cached_git = probe(lambda: g.require_cached_git(g.receipt(receipts['Cargo.lock'])))
    registry = probe(g.registry_base)
    inventory = old_inventory(g, g.receipt(receipts['Cargo.lock']), manifests)
    store.dump('candidate-input-observation.json', dict(schema='kle-resolver-builder-candidate-observation-v1',
        observed_at=utc(), candidate_only=True, whole_source_frozen=False, actual_attempt_created=False,
        head=g.git_raw('rev-parse', 'HEAD').decode().strip(),
        branch=g.git_raw('symbolic-ref', '--short', 'HEAD').decode().strip(),
        tool_binaries=binary, runtime_tools=runtime, config_absence=g.absent_configs(),
        git_cache_inventory=git, cached_git_preauthentication=cached_git,
        registry_endpoint=registry, old_inventory=inventory,
        retained_old=receipts, controllers=controllers, official_records=official,
        manifest_candidate_data=candidate,
        correction=g.descriptor(CORRECTION), fixed_attempt_absent=True,
        remaining_live_inputs=remaining()))
    no_attempt(g)


def probe(operation):
    try:
        value = operation()
        return dict(state='passed', value=str(value) if isinstance(value, Path) else value)
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        return dict(state='refused', error=type(error).__name__ + ': ' + str(error))


def remaining():
    return ['Parent separately adopts exact two manifest candidates; this builder never applies them.',
            'All source/controller/ordinary-repair writers finish before parent invokes prepare.',
            'After parent manifest adoption and admission, seal authenticates the current full-source snapshot.',
            'Re-observe HEAD/branch/status, old724 lock, source17, full source universe and mandatory closure.',
            'Rehash actual binaries/runtime resolution, official saved records, config absence and local Git cache.',
            'Fresh 12GiB/6GiB and KRR positive-or-unknown yields own; nice19 and one-job/thread policy.',
            'Parent inspects concrete unconsumed frame; launch/ownership/native/T0 remain separate gates.']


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


def current_source(g):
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


def verify_pins(g):
    controller_inventory(g)
    pins = g.load(BASE / 'PIN-MANIFEST.json')
    paths = {path.relative_to(ROOT).as_posix() for path in sealed_paths(g)}
    g.require(paths == set(pins['candidate_artifacts']), 'sealed SDK/artifact path set differs')
    g.require(set(pins['installed_controllers']) == set(g.CONTROLLERS), 'pinned controllers must be exact15')
    for path, expected in pins['candidate_artifacts'].items():
        g.require(g.sha(g.read(ROOT / path)) == expected, 'candidate artifact drift: ' + path)
    for name in g.CONTROLLERS:
        expected = pins['installed_controllers'][name]
        g.require(g.sha(g.read(CONTROLLER / name)) == expected
                  == g.sha(g.read(BASE / 'retained/controller15' / name)), 'installed controller drift: ' + name)
    g.require(g.descriptor(CORRECTION) == pins['parent_correction'], 'parent correction changed')
    g.require(g.descriptor(HISTORY) == pins['historical_before'], 'historical old-input observation changed')
    g.require(g.load(CURRENT_SOURCE) == current_source(g), 'current source manifest drift')
    return g.load(BASE / 'candidate-input-observation.json')


def seal_candidate(g):
    no_attempt(g)
    controller_inventory(g)
    # manifest自身はtmp内でsource閉包の外。pinは最後に書き、循環を作らない。
    g.dump(CURRENT_SOURCE, current_source(g))
    paths = sealed_paths(g)
    g.dump(BASE / 'PIN-MANIFEST.json', dict(schema='kle-resolver-frame-builder-pins-v1',
        observed_at=utc(), candidate_only=True, whole_source_frozen=False,
        candidate_artifacts={str(path.relative_to(ROOT)): g.sha(g.read(path)) for path in sorted(paths)},
        installed_controllers={name: g.sha(g.read(CONTROLLER / name)) for name in g.CONTROLLERS},
        parent_correction=g.descriptor(CORRECTION), historical_before=g.descriptor(HISTORY)))


def bounded_command(argv, timeout=0.5):
    result = subprocess.run(argv, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, timeout=timeout, check=True,
                            env={'PATH': '/usr/bin:/bin', 'LC_ALL': 'C'})
    if len(result.stdout) > 16 * 1024 ** 2:
        raise ValueError('process observation byte cap')
    return result.stdout


def foreign_gate(g):
    # 他者へsignalを送らず、自分の準備だけを中断する。
    rows = bounded_command(['/bin/ps', '-axo', 'pid=,ucomm=,args=']).decode().splitlines()
    for row in rows:
        fields = row.split(None, 2)
        g.require(len(fields) >= 2, 'unknown process row; yield own')
        pid, command = fields[:2]
        if Path(command).name not in ('cargo', 'rustc', 'rustdoc'):
            continue
        g.require('katana-render-runtime' not in row and 'katana_render_runtime' not in row,
                  'KRR-positive; yield own')
        cwd = bounded_command([shutil.which('lsof'), '-a', '-p', pid, '-d', 'cwd', '-Fn']).decode()
        names = [line[1:] for line in cwd.splitlines() if line.startswith('n')]
        g.require(len(names) == 1 and names[0].startswith('/')
                  and 'katana-render-runtime' not in names[0], 'KRR-positive or unknown cwd; yield own')
    return dict(observed_at=utc(), policy='KRR-positive-or-unknown-yields-own', no_foreign_signal=True)


def prepare_parent(g, writers_finished):
    g.require(writers_finished, 'parent must establish all source writers finished')
    g.require(os.getpriority(os.PRIO_PROCESS, 0) >= 19, 'nice19 required')
    no_attempt(g)
    observed = verify_pins(g)
    for name, expected in g.MANIFESTS.items():
        g.require(g.sha(g.read(ROOT / name)) == expected, 'parent manifest adoption missing: ' + name)
    old = observed['retained_old']['Cargo.lock']
    raw = g.receipt(old)
    g.require(g.read(ROOT / 'Cargo.lock') == raw and len(g.package_map(raw)) == 724, 'old724 current lock')
    history = g.load(HISTORY)['files']
    old17 = {n: observed['retained_old'][n] for n in history if n.endswith('Cargo.toml')}
    g.require(len(old17) == 17, 'old17 closure')
    for name, desc in old17.items():
        g.require(g.sha(g.receipt(desc)) == history[name], 'old17 retained history differs')
    binaries, runtime = tools(g)
    absence = g.absent_configs()
    git = g.git_inventory(raw)
    g.require_cached_git(raw)
    g.registry_base()
    for name, desc in observed['official_records'].items():
        previous, requested, checksum = g.KNOWN[name]
        packages = g.package_map(raw)
        g.official_record(g.receipt(desc), name, requested, checksum)
        g.official_record(g.receipt(desc), name, previous,
                          packages[(name, previous, g.REGISTRY_SOURCE)]['checksum'])
    source = g.source_universe()
    state = g.git_state()
    g.require(bytes.fromhex(state['branch']).decode().strip() == 'refs/heads/release/v0.1.0', 'release branch')
    g.require(bytes.fromhex(state['stashes']) == b'', 'stash must remain empty')
    foreign = foreign_gate(g)
    capacity(g)
    no_attempt(g)
    # mkdirは既存pathを上書きしない。失敗後もrootやmarkerを削除・再利用しない。
    g.OUT.mkdir(mode=0o700)
    g.FRAME.mkdir(mode=0o700)
    (g.OUT / 'controller').mkdir(mode=0o700)
    store = Store(g, g.FRAME)
    for name in g.CONTROLLERS:
        g.write(g.OUT / 'controller' / name, g.read(CONTROLLER / name))
        g.require(g.sha(g.read(g.OUT / 'controller' / name))
                  == g.sha(g.read(BASE / 'retained/controller15' / name)), 'copied controller differs from candidate')
    inventory = store.dump('inputs/old-inventory.json', old_inventory(g, raw,
        {n: history[n] for n in old17}))
    status = store.put('inputs/git-status.nul', g.git_raw('status', '--porcelain=v1', '-z'))
    head = g.git_raw('rev-parse', 'HEAD').decode().strip()
    branch = g.git_raw('symbolic-ref', '--short', 'HEAD').decode().strip()
    observation = store.dump('inputs/parent-observation.json', parent_observation(g, head, branch, inventory, status))
    git_desc = store.dump('inputs/git-cache-inventory.json', git)
    store.dump('inputs/preparation-observation.json', dict(observed_at=utc(), config_absence=absence,
        foreign=foreign, limits=g.LIMITS, parent_writers_finished_asserted=True,
        source17_current={n: g.sha(g.read(ROOT / n)) for n in old17}, candidate_only=True,
        current_source_manifest=g.descriptor(CURRENT_SOURCE), semantic_contract_satisfied=False, release_approved=False))
    implementation = {str(p): g.sha(g.read(p)) for p in g.mandatory_files(copied=False)}
    pins = g.load(BASE / 'PIN-MANIFEST.json')
    implementation.update({str(ROOT / p): digest for p, digest in pins['candidate_artifacts'].items()})
    for path in (BASE / 'PIN-MANIFEST.json', CURRENT_SOURCE, CORRECTION):
        implementation[str(path)] = g.sha(g.read(path))
    review = review_value(g, observation, old, {n: old17[n] for n in g.MANIFESTS}, implementation,
                          binaries, observed['official_records'], runtime, git_desc)
    g.validate_review(review)
    store.dump('resolver-review.json', review)
    g.require(g.source_universe() == source and g.git_state() == state, 'source/git changed during preparation')
    g.require(g.git_inventory(raw) == git and g.absent_configs() == absence, 'cache/config changed during preparation')
    foreign_gate(g)
    verify_pins(g)
    g.prepare()
    g.verify_prepared()
    verify_pins(g)
    g.require(g.source_universe() == source and g.git_state() == state, 'source/git changed during freeze')
    capacity(g)
    g.require(not os.path.lexists(g.FRAME / 'resolver-consumed.json'), 'unexpected consumed marker')
    print('Prepared unconsumed frame only; parent review required. Cargo/native not run.')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('operation', choices=('capture-candidate', 'seal-candidate', 'prepare-after-parent-adoption'))
    parser.add_argument('--all-writers-finished', action='store_true')
    args = parser.parse_args()
    g = guard()
    g.require(Path(sys.executable).resolve() == g.PYTHON, 'fixed Python required')
    def expired(_signal, _frame):
        raise TimeoutError('600-second HOST preparation budget; no retry or cleanup')
    signal.signal(signal.SIGALRM, expired)
    signal.setitimer(signal.ITIMER_REAL, 600)
    if args.operation == 'capture-candidate':
        g.require(not args.all_writers_finished, 'capture is not a full-source freeze')
        capture_candidate(g)
    elif args.operation == 'seal-candidate':
        g.require(not args.all_writers_finished, 'seal is not a full-source freeze')
        seal_candidate(g)
    else:
        prepare_parent(g, args.all_writers_finished)


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        print('HOST preparation refused: ' + str(error), file=sys.stderr)
        raise SystemExit(1)
