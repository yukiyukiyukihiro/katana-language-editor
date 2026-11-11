#!/usr/bin/env python3
"""Fixed, provisional dependency collection; never SDK acceptance."""

import argparse
import ast
import datetime
import hashlib
import importlib.util
import importlib.abc
import importlib.machinery
import json
import os
from pathlib import Path
import re
import signal as alarm
import stat
import subprocess
import sys
import time
import tomllib
import uuid
import types

ROOT = Path('/Users/hiroyuki_furuno/works/private/katana-language-editor')
OUT = ROOT / 'tmp/acceptance/dependency-owned-resolver-attempt-01'
FRAME = OUT / 'frame'
ENGINE = ROOT / 'scripts/testing/git_object_sdk'
HOME = Path('/Users/hiroyuki_furuno')
REGISTRY = HOME / '.cargo/registry'
TARGET = ROOT / 'tmp/acceptance/kle-owned-runtime-build-20261022'
TRIPLE = 'aarch64-apple-darwin'
PYTHON = HOME / '.pyenv/versions/3.14.3/bin/python3.14'
TOOLCHAIN = HOME / '.rustup/toolchains/1.99.1-aarch64-apple-darwin/bin'
OLD_LOCK = '236f4859f96c8c8bb3aa5464af5df3dfd2cf96e9b01b0fe6405e349a76069133'
SOURCE_BEFORE = ROOT / 'tmp/acceptance/gix-087-migration-evaluation-20261024/source-before.json'
MANIFESTS = {
    'Cargo.toml': '164565d0684a04035cda0b58416883688ae72d76dac606eb25a410c621755e76',
    'tools/katana-parity-check/Cargo.toml': '1aea539a15bd15a4bcac542597963896fd1ec6b121dffa8ef1ab6176d22af418',
}
ROLES = ('cargo-version', 'rustc-version', 'update', 'fetch', 'metadata-full', 'metadata-target')
OLD_CONTROLLERS = ('prepare.sh', 'launch.sh', 'run.sh', 'stages.sh', 'phase.sh',
                   'measure.py', 'source_freeze.py', 'frame_guard.py', 'owned_control.py', 'anchor.sh')
NEW_CONTROLLERS = ('resolver_prepare.sh', 'resolver_launch.sh', 'resolver_run.sh',
                   'resolver_stages.sh', 'resolver_guard.py')
CONTROLLERS = OLD_CONTROLLERS + NEW_CONTROLLERS
REGISTRY_SOURCE = 'registry+https://github.com/rust-lang/crates.io-index'
KNOWN = {
    'katana-ui-core': ('0.4.3', '0.4.4', '00ebcd8a23074da123faa874027fd14c8c42ea21a844351ea7fd5fa44e2d3e6f'),
    'gix-odb': ('0.86.0', '0.87.0', '941b5b99fed282a5b05b54ea486c36c76b558afe151e6804c3acdd5c8f3c3459'),
    'gix-pack': ('0.76.0', '0.77.0', 'e2ef461798b1e6cb652192c69dfc9658dfc1bab457ef812dd1ab85d75104cbef'),
    'gix-zlib': ('0.3.0', '0.4.0', '7c5b29808570149d86f417184605111ede9dda5aa06015e9ea6da07f0c3ca41e'),
}
LIMITS = dict(free_floor_kib=12582912, growth_cap_kib=6291456, timeout_seconds=600,
              kill_grace_seconds=10, sample_seconds=1, foreign_seconds=0.5, nice_min=19,
              jobs=1, rust_test_threads=1, rayon_threads=1)
RUNTIME_TOOLS = {'bash', 'gtimeout', 'git', 'ps', 'lsof', 'du', 'df', 'shasum', 'sort',
                 'readlink', 'awk', 'tee', 'sleep', 'mkdir', 'cmp', 'date'}
CAP = 128 * 1024 ** 2
JSON_CAP = 16 * 1024 ** 2


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def keys(value, expected):
    require(isinstance(value, dict) and set(value) == set(expected), 'unknown/missing object fields')


def safe(path, directory=False):
    path = Path(path)
    require(path.is_absolute() and str(path) == str(path.resolve()) and '..' not in path.parts,
            'noncanonical/symlink path')
    require(not any(p.is_symlink() for p in (path, *path.parents)), 'symlink ancestor')
    info = path.stat()
    require(stat.S_ISDIR(info.st_mode) if directory else stat.S_ISREG(info.st_mode), 'nonregular input')
    return path


def read(path, cap=CAP):
    return retained_file(path, cap)[0]


def retained_file(path, cap=CAP):
    path = safe(path)
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), 'rb') as stream:
        before = os.fstat(stream.fileno())
        require(stat.S_ISREG(before.st_mode) and before.st_size <= cap, 'input type/byte cap')
        require(file_identity(before) == file_identity(path.lstat()), 'path/FD differs before read')
        raw = stream.read(cap + 1)
        after = os.fstat(stream.fileno())
        require(len(raw) <= cap and len(raw) == before.st_size
                and file_identity(before) == file_identity(after)
                == file_identity(path.lstat()), 'growing/replaced FD/path input')
    return raw, dict(dev=after.st_dev, ino=after.st_ino, mode=after.st_mode,
                     uid=after.st_uid, size=after.st_size,
                     mtime_ns=after.st_mtime_ns, ctime_ns=after.st_ctime_ns)


def file_identity(info):
    # 読取り自体で変わるatimeは、内容・所有identityの変化と区別する。
    return (info.st_dev, info.st_ino, info.st_mode, info.st_uid, info.st_size, info.st_mtime_ns, info.st_ctime_ns)


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def descriptor(path):
    return dict(path=str(safe(path)), sha256=sha(read(path)))


def pairs(items):
    value = {}
    for key, item in items:
        require(key not in value, 'duplicate JSON key')
        value[key] = item
    return value


def invalid(_value):
    raise ValueError('nonfinite JSON number')


def decode(raw):
    require(len(raw) <= JSON_CAP, 'JSON byte cap')
    value = json.loads(raw, object_pairs_hook=pairs, parse_constant=invalid,
                       parse_float=lambda token: finite_float(token))
    def visit(item, depth=0):
        require(depth <= 32, 'JSON depth cap')
        if isinstance(item, dict):
            for nested in item.values():
                visit(nested, depth + 1)
        elif isinstance(item, list):
            require(len(item) <= 100000, 'JSON item cap')
            for nested in item:
                visit(nested, depth + 1)
        elif type(item) is int:
            require(abs(item) <= sys.maxsize, 'JSON integer overflow')
    visit(value)
    return value


def finite_float(token):
    import math
    value = float(token)
    require(math.isfinite(value), 'JSON float overflow')
    return value


def load(path):
    return decode(read(path, JSON_CAP))


def receipt(value):
    keys(value, ('path', 'sha256'))
    require(isinstance(value['path'], str) and str(Path(value['path'])) == value['path'], 'descriptor path')
    require(isinstance(value['sha256'], str) and re.fullmatch('[0-9a-f]{64}', value['sha256']), 'descriptor SHA')
    raw = read(value['path'])
    require(sha(raw) == value['sha256'], 'descriptor changed')
    return raw


def write(path, raw):
    path = Path(path)
    safe(path.parent, True)
    require(len(raw) <= CAP, 'output byte cap')
    with os.fdopen(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600), 'wb') as stream:
        stream.write(raw)
        stream.flush()
        os.fsync(stream.fileno())
    return descriptor(path)


def dump(path, value):
    return write(path, json.dumps(value, sort_keys=True, indent=2, allow_nan=False).encode() + b'\n')


def canonical(value):
    return sha(json.dumps(value, sort_keys=True, separators=(',', ':'), allow_nan=False).encode())


def fixed_commands():
    cargo, rustc = str(TOOLCHAIN / 'cargo'), str(TOOLCHAIN / 'rustc')
    manifest = ['--manifest-path', str(ROOT / 'Cargo.toml')]
    metadata = [cargo, 'metadata', *manifest, '--locked', '--offline', '--format-version', '1']
    return {
        'cargo-version': [cargo, '-vV'], 'rustc-version': [rustc, '-vV'],
        'update': [cargo, 'update', *manifest],
        'fetch': [cargo, 'fetch', *manifest, '--locked'],
        'metadata-full': [*metadata, '--all-features'],
        'metadata-target': [*metadata, '--filter-platform', TRIPLE],
    }


def fixed_env(online=False):
    return dict(HOME=str(HOME), PATH=str(TOOLCHAIN) + ':/usr/local/bin:/opt/homebrew/bin:/usr/bin:/bin',
                TMPDIR=str(FRAME / 'scratch'), LANG='C', LC_ALL='C', TZ='UTC',
                RUSTC=str(TOOLCHAIN / 'rustc'), RUSTUP_TOOLCHAIN='1.99.1',
                CARGO_BUILD_JOBS='1', RUST_TEST_THREADS='1', RAYON_NUM_THREADS='1',
                CARGO_INCREMENTAL='0', CARGO_TARGET_DIR=str(TARGET),
                CARGO_REGISTRIES_CRATES_IO_PROTOCOL='sparse', CARGO_NET_GIT_FETCH_WITH_CLI='false',
                CARGO_NET_RETRY='0', CARGO_HTTP_TIMEOUT='20', CARGO_NET_OFFLINE='false' if online else 'true')


def config_paths():
    paths = {HOME / '.cargo/config', HOME / '.cargo/config.toml'}
    for parent in (ROOT, *ROOT.parents):
        paths.update(parent / name for name in ('.cargo/config', '.cargo/config.toml',
                                               'rust-toolchain', 'rust-toolchain.toml'))
    return sorted(paths)


def absent_configs():
    for path in config_paths():
        require(not os.path.lexists(path), 'unsupported cargo/toolchain config: ' + str(path))
        require(not any(p.is_symlink() for p in path.parents), 'config parent symlink')
    return [dict(path=str(path), state='absent') for path in config_paths()]


def git_raw(*args):
    result = subprocess.run(['/usr/bin/git', '-C', str(ROOT), *args], stdin=subprocess.DEVNULL,
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True, timeout=1,
                            env={'PATH': '/usr/bin:/bin', 'LC_ALL': 'C', 'GIT_OPTIONAL_LOCKS': '0'})
    require(len(result.stdout) <= JSON_CAP, 'git inventory cap')
    return result.stdout


def nul(raw):
    require(not raw or raw.endswith(b'\0'), 'unterminated path list')
    names = raw[:-1].split(b'\0') if raw else []
    require(all(names) and len(set(names)) == len(names), 'duplicate/empty path')
    return names


def source_universe():
    names = set(nul(git_raw('ls-files', '--cached', '--others', '--exclude-standard', '-z')))
    deleted = set(nul(git_raw('ls-files', '--deleted', '-z')))
    names.discard(b'Cargo.lock')
    deleted.discard(b'Cargo.lock')
    result = {}
    for raw in sorted(names):
        relative = Path(os.fsdecode(raw))
        require(not relative.is_absolute() and '..' not in relative.parts, 'source traversal')
        path = ROOT / relative
        if raw in deleted:
            result[str(path)] = {'kind': 'deleted-tracked'}
        else:
            safe(path)
            result[str(path)] = {'kind': 'file', 'sha256': sha(read(path))}
    require(len(result) <= 100000, 'source count cap')
    return result


def tree(root):
    safe(root, True)
    result = []
    for directory, directories, names in os.walk(root, followlinks=False):
        for name in directories:
            safe(Path(directory) / name, True)
        for name in names:
            if name.endswith(('.pyc', '.pyo')):
                continue
            result.append(safe(Path(directory) / name))
            require(len(result) <= 100000, 'tree count cap')
    return sorted(result)


def mandatory_files(copied=True):
    paths = set(tree(ENGINE))
    paths.update(path for path in (ROOT / 'scripts/__init__.py', ROOT / 'scripts/testing/__init__.py') if path.exists())
    if copied:
        paths.update(FRAME / 'controller' / name for name in CONTROLLERS)
    paths.update(OUT / 'controller' / name for name in CONTROLLERS)
    # 旧証拠・fixtureをsource17の新意味契約へ変換せずfreezeする。
    syntax = ast.parse(read(ENGINE / 'controller/frame_guard.py'))
    legacy = next(ast.literal_eval(node.value) for node in syntax.body
                  if isinstance(node, ast.Assign) and any(isinstance(t, ast.Name)
                  and t.id == 'LEGACY_REQUIRED' for t in node.targets))
    paths.update(ROOT / name for name in legacy if name != 'Cargo.lock')
    paths.add(SOURCE_BEFORE)
    v5 = ROOT / 'tmp/acceptance/release-kuc-contract-adapter-v5-20261024'
    v5_pin = v5 / 'FINAL-PINS.json'
    require(sha(read(v5_pin)) == 'e3ef535e48e0606be2039153a321a178b0bea0838948b488f628599e6208ab4e', 'old v5 pin changed')
    paths.add(v5_pin)
    for relative, digest in load(v5_pin)['artifacts'].items():
        path = v5 / relative
        require(path.is_relative_to(v5) and '..' not in path.parts and sha(read(path)) == digest, 'immutable v5 artifact changed')
        paths.add(path)
    v5_review = ROOT / 'tmp/acceptance/release-kuc-contract-adapter-review-v5-20261024/REVIEW-PINS.json'
    require(sha(read(v5_review)) == '033938eede32b4d520a82e46e54e0e3a98c55bc99ea34e6b121578d8f7f1042b', 'v5 review changed')
    paths.add(v5_review)
    history = load(SOURCE_BEFORE)
    paths.update(ROOT / name for name in history['files'] if name.endswith('Cargo.toml'))
    return paths


def package_map(raw):
    value = tomllib.loads(raw.decode('utf-8'))
    keys(value, ('version', 'package'))
    require(type(value['version']) is int and value['version'] in (3, 4), 'lock format')
    packages = value['package']
    require(isinstance(packages, list) and 0 < len(packages) <= 100000, 'package count')
    result = {}
    for package in packages:
        require(isinstance(package, dict) and {'name', 'version'} <= set(package)
                and set(package) <= {'name', 'version', 'source', 'checksum', 'dependencies', 'replace'}, 'package shape')
        require(all(isinstance(package[k], str) and package[k] for k in ('name', 'version')), 'package identity')
        source = package.get('source', '')
        require(isinstance(source, str), 'package source')
        identity = (package['name'], package['version'], source)
        require(identity not in result, 'duplicate lock identity')
        if source.startswith('registry+'):
            require(source == REGISTRY_SOURCE and re.fullmatch('[0-9a-f]{64}', package.get('checksum', '')), 'registry source/checksum')
        elif source:
            require(source.startswith('git+') and re.search(r'#[0-9a-f]{40}$', source), 'unsupported source/revision')
        dependencies = package.get('dependencies', [])
        require(isinstance(dependencies, list) and all(isinstance(d, str) for d in dependencies)
                and len(set(dependencies)) == len(dependencies), 'dependency edges')
        result[identity] = package
    return result


def whole_lock_diff(before, after):
    old, new = package_map(before), package_map(after)
    # git/localのidentityとedgeは更新不可。registryは全差分を未承認候補として保持する。
    old_fixed = {key: value for key, value in old.items() if key[2] != REGISTRY_SOURCE}
    new_fixed = {key: value for key, value in new.items() if key[2] != REGISTRY_SOURCE}
    require(old_fixed == new_fixed, 'git/local identity or edges changed')
    replacements = []
    for name, (previous, requested, checksum) in KNOWN.items():
        old_rows = [p for key, p in old.items() if key[0] == name]
        new_rows = [p for key, p in new.items() if key[0] == name]
        require(len(old_rows) == len(new_rows) == 1, 'known pin missing/duplicated')
        require(old_rows[0]['version'] == previous and old_rows[0].get('source') == REGISTRY_SOURCE,
                'known old pin differs')
        require(new_rows[0]['version'] == requested and new_rows[0].get('source') == REGISTRY_SOURCE
                and new_rows[0].get('checksum') == checksum, 'known new pin differs')
        replacements.append(dict(name=name, before=old_rows[0], after=new_rows[0]))
    changed = [dict(identity=list(key), before=old.get(key), after=new.get(key))
               for key in sorted(set(old) | set(new)) if old.get(key) != new.get(key)]
    return dict(schema='kle-dependency-whole-lock-diff-v2', before_package_count=len(old),
                after_package_count=len(new), known_replacements=replacements, changes=changed,
                changed_registry=[row for row in changed if row['identity'][2] == REGISTRY_SOURCE],
                fixed_git_local_equal=True, candidate_only=True, release_approved=False)


def lock_stat(path):
    return retained_file(path)[1]


def official_record(raw, name, version, checksum, *, require_available=True):
    records = [decode(line) for line in raw.splitlines() if line]
    selected = [row for row in records if row.get('name') == name and row.get('vers') == version]
    require(len(selected) == 1 and type(selected[0].get('yanked')) is bool
            and (not require_available or selected[0]['yanked'] is False)
            and selected[0].get('cksum') == checksum, 'official record missing/yanked/checksum')
    return selected[0]


def sparse_records(raw):
    # Cargo sparse cache: binary header + etag + version/NUL/JSON pairs.
    records = []
    for chunk in raw.split(b'\0'):
        if chunk.startswith(b'{'):
            records.append(decode(chunk))
    require(records, 'sparse cache record missing')
    return records


def registry_base():
    safe(REGISTRY, True)
    index = REGISTRY / 'index/index.crates.io-1949cf8c6b5b557f'
    safe(index, True)
    config = load(index / 'config.json')
    require(config.get('dl') == 'https://static.crates.io/crates'
            and set(config) <= {'dl', 'api', 'auth-required'} and config.get('auth-required', False) is False,
            'nonofficial registry download endpoint')
    return index


def registry_closure(packages, directory):
    index = registry_base()
    result = []
    for package in packages:
        name, version, checksum = (package[k] for k in ('name', 'version', 'checksum'))
        require(re.fullmatch('[A-Za-z0-9_-]+', name) and re.fullmatch('[A-Za-z0-9.+_-]+', version), 'registry path')
        relative = ('1/' + name if len(name) == 1 else '2/' + name if len(name) == 2 else
                    '3/' + name[0] + '/' + name if len(name) == 3 else name[:2] + '/' + name[2:4] + '/' + name)
        index_path = index / '.cache' / relative
        raw = read(index_path)
        record = official_record(b'\n'.join(json.dumps(r).encode() for r in sparse_records(raw)), name, version, checksum)
        archive = REGISTRY / 'cache/index.crates.io-1949cf8c6b5b557f' / (name + '-' + version + '.crate')
        require(sha(read(archive)) == checksum, 'archive checksum differs from actual lock/index')
        source = REGISTRY / 'src/index.crates.io-1949cf8c6b5b557f' / (name + '-' + version)
        from scripts.testing.git_object_sdk import msrv_capture_context as context
        _relative, observed = context.registry_inventory(source, archive, checksum)
        checksum_file = source / '.cargo-checksum.json'
        retained = write(directory / (name + '-' + version + '.index.raw'), raw)
        result.append(dict(name=name, version=version, source=REGISTRY_SOURCE, checksum=checksum,
                           official_record=record, index=retained, archive=descriptor(archive),
                           checksum_file=descriptor(checksum_file) if checksum_file.exists() else None,
                           files=observed))
    return result


def changed_registry_records(diff, directory):
    index = registry_base()
    records = []
    for row in diff['changed_registry']:
        package = row['after'] if row['after'] is not None else row['before']
        name, version = package['name'], package['version']
        require(re.fullmatch('[A-Za-z0-9_-]+', name), 'changed registry package name')
        relative = ('1/' + name if len(name) == 1 else '2/' + name if len(name) == 2 else
                    '3/' + name[0] + '/' + name if len(name) == 3 else name[:2] + '/' + name[2:4] + '/' + name)
        raw = read(index / '.cache' / relative)
        official = official_record(b'\n'.join(json.dumps(r).encode() for r in sparse_records(raw)),
                                   name, version, package['checksum'], require_available=row['after'] is not None)
        retained = write(directory / (uuid.uuid4().hex + '.index.raw'), raw)
        records.append(dict(identity=row['identity'], before=row['before'], after=row['after'],
                            official_record=official, index=retained,
                            candidate_only=True, semantic_contract_satisfied=False))
    return records


class Scope:
    def __init__(self):
        self.output, self.frame, self.repo = OUT, FRAME, ROOT
        self.freeze_value = load(FRAME / 'resolver-freeze.json')
        validate_freeze(self.freeze_value)
        self.plan = decode(receipt(self.freeze_value['plan']))
        self.review = decode(receipt(self.freeze_value['review']))
        self.verify_sources_configs_plan()
        marker = load(FRAME / 'resolver-consumed.json')
        keys(marker, ('schema', 'frame_id', 'run_id', 'repo', 'frame', 'freeze', 'consumed_ns'))
        require(marker['schema'] == 'kle-dependency-resolver-consumed-v1'
                and marker['freeze'] == descriptor(FRAME / 'resolver-freeze.json')
                and marker['repo'] == str(ROOT) and marker['frame'] == str(FRAME)
                and marker['frame_id'] == self.plan['frame_id']
                and re.fullmatch('[0-9a-f]{32}', marker['run_id'])
                and type(marker['consumed_ns']) is int and 0 < marker['consumed_ns'] <= time.monotonic_ns(), 'consumed binding')
        self.identity = dict(frame_id=marker['frame_id'], run_id=marker['run_id'],
                             controller_files=self.freeze_value['controller_files'])
        self.binding = dict(frame_id=marker['frame_id'], run_id=marker['run_id'],
                            controller_sha256=canonical(self.identity['controller_files']))
        self.current_role = None
        self.verify_lock_for_current_role()

    @property
    def resource_policy(self):
        return dict(owned_root=str(TARGET), timeout_seconds=600, free_floor_bytes=12 * 1024 ** 3,
                    growth_cap_bytes=6 * 1024 ** 3, du_df_sample_timeout_seconds=1,
                    foreign_observation_timeout_seconds=0.5, ownership_verified=True,
                    measurement_active=True, postflight_required=True)

    def verify_sources_configs_plan(self):
        freeze = self.freeze_value
        validate_plan(self.plan, self.review)
        require(absent_configs() == freeze['config_absence'], 'config absence changed')
        require(source_universe() == decode(receipt(freeze['source_snapshot'])), 'source set/type/hash changed')
        for path, digest in freeze['source_files'].items():
            require(sha(read(path)) == digest, 'frozen source changed: ' + path)
        require(set(freeze['controller_files']) == {'controller/' + n for n in CONTROLLERS}, 'resolver controller exact15')
        for name in CONTROLLERS:
            digest = freeze['controller_files']['controller/' + name]
            require(sha(read(FRAME / 'controller' / name)) == sha(read(OUT / 'controller' / name)) == digest,
                    'live/copied controller mismatch')
        for desc in self.plan['tool_binaries'].values():
            receipt(desc)
        for desc in self.review['runtime_tools'].values():
            receipt(desc)
        verify_runtime_tools(self.review['runtime_tools'])
        require(load(FRAME / 'resolver-lease.json') == dict(schema='kle-dependency-resolver-lease-v1',
                frame_id=self.plan['frame_id'], state='active', mutable_source='Cargo.lock', mutation_window='update-only'), 'lease changed')
        receipt(freeze['lease'])
        require(git_state() == decode(receipt(freeze['git_state'])), 'HEAD/index/stash/ref state changed')
        require(git_inventory(receipt(freeze['old_before'])) == decode(receipt(freeze['git_source_inventory'])), 'git cache inventory changed')

    def verify_lock_for_current_role(self):
        opened = FRAME / 'lock-window-open.json'
        closed = FRAME / 'updated-lock.json'
        if closed.exists():
            value = load(closed)
            keys(value, ('schema', 'frame_id', 'run_id', 'controller_sha256', 'before', 'after',
                         'actual_root_stat', 'update_process', 'lock_diff', 'candidate_only',
                         'semantic_contract_satisfied', 'release_approved'))
            require(value['schema'] == 'kle-dependency-resolver-lock-candidate-v1'
                    and all(value[k] == self.binding[k] for k in self.binding)
                    and value['candidate_only'] is True and value['semantic_contract_satisfied'] is False
                    and value['release_approved'] is False, 'candidate frame/run/phase mismatch')
            require(decode(receipt(value['lock_diff'])) == whole_lock_diff(receipt(value['before']), receipt(value['after'])),
                    'actual whole lock diff changed')
            require(read(ROOT / 'Cargo.lock') == receipt(value['after'])
                    and lock_stat(ROOT / 'Cargo.lock') == value['actual_root_stat'], 'after lock bytes/identity changed')
            return
        if opened.exists():
            value = load(opened)
            require(value == dict(role='update', frame_id=self.plan['frame_id'], run_id=self.binding['run_id']), 'lock window binding')
            if (FRAME / 'lock-window-closed.json').exists():
                require((FRAME / 'update-wait-boundary.json').is_file(), 'window closed without valid candidate')
                boundary = load(FRAME / 'update-wait-boundary.json')
                require(boundary['exit_code'] == 0 and boundary['binding'] == self.binding,
                        'window closed without valid wait boundary')
                raw, info = retained_file(ROOT / 'Cargo.lock')
                require(raw == receipt(boundary['after']) and info == boundary['actual_root_stat'],
                        'lock changed after wait boundary')
            return
        require(read(ROOT / 'Cargo.lock') == receipt(self.plan['old_before']), 'before lock changed outside update')

    def retain_checkpoint(self, phase, observed):
        return dump(FRAME / 'guard-checkpoints' / (uuid.uuid4().hex + '.json'),
                    dict(phase=phase, binding=self.binding, observed=observed,
                         lock_window='update' if (FRAME / 'lock-window-open.json').exists()
                         and not (FRAME / 'lock-window-closed.json').exists()
                         and not (FRAME / 'updated-lock.json').exists() else 'immutable'))


def git_state():
    return {name: git_raw(*args).hex() for name, args in {
        'head': ('rev-parse', 'HEAD'), 'branch': ('symbolic-ref', 'HEAD'),
        'refs': ('show-ref',), 'stashes': ('stash', 'list'),
        'index': ('ls-files', '--stage', '-z'),
    }.items()}


def git_inventory(old_lock):
    require(sha(old_lock) == OLD_LOCK, 'Git scope requires authenticated old lock')
    helper = _git_scope_helper()
    boundary = types.SimpleNamespace(require=require, safe=safe, read=read,
                                     sha=sha, package_map=package_map)
    return helper.inventory(old_lock, HOME / '.cargo/git', boundary)


def _git_scope_helper():
    deadline = time.monotonic() + 1
    path = ENGINE / '_resolver_git_scope.py'
    raw = read(path)
    require(sha(raw) == '678236dfa4a3629f6a0b79603cecc824fac95e596554550b5d2652b383c4f43f',
            'unreviewed resolver Git helper bytes')
    helper = types.ModuleType('_resolver_git_scope_retained')
    helper.__file__ = str(path)
    code = compile(raw, str(path), 'exec', dont_inherit=True)
    require(time.monotonic() < deadline, 'resolver Git helper load budget')
    exec(code, helper.__dict__)
    require(time.monotonic() < deadline, 'resolver Git helper import budget')
    return helper


def require_cached_git(old_lock):
    git_inventory(old_lock)


def validate_plan(plan, review):
    keys(plan, ('schema', 'repo', 'output', 'frame_id', 'review', 'source_inventory', 'config_absence',
                'git_source_inventory', 'tool_binaries', 'manifest_after', 'old_before', 'env_offline',
                'env_registry', 'target', 'mutation', 'limits'))
    require(plan['schema'] == 'kle-dependency-resolver-plan-v1' and plan['repo'] == str(ROOT)
            and plan['output'] == str(OUT) and plan['target'] == TRIPLE
            and isinstance(plan['frame_id'], str) and re.fullmatch('[A-Za-z0-9._-]{1,80}', plan['frame_id']), 'fixed plan identity')
    require(plan['limits'] == LIMITS and all(type(plan['limits'][k]) is type(v) for k, v in LIMITS.items()), 'fixed limits')
    require(plan['manifest_after'] == MANIFESTS == review['manifest_after']
            and plan['old_before'] == review['old_before'] and plan['old_before']['sha256'] == OLD_LOCK,
            'review manifest/before mismatch')
    require(plan['mutation'] == dict(path=str(ROOT / 'Cargo.lock'), window='update-only'), 'lock-only window')
    require(plan['env_offline'] == fixed_env() and plan['env_registry'] == fixed_env(True), 'fixed complete environment')
    require(plan['tool_binaries'] == review['tool_binaries'], 'tool review mismatch')
    keys(plan['tool_binaries'], ('cargo', 'rustc', 'python'))
    for name, path in dict(cargo=TOOLCHAIN / 'cargo', rustc=TOOLCHAIN / 'rustc', python=PYTHON).items():
        require(plan['tool_binaries'][name]['path'] == str(path), 'fixed tool path')
    require(plan['review'] == descriptor(FRAME / 'resolver-review.json'), 'review descriptor differs')
    require(decode(receipt(plan['review'])) == review, 'plan review bytes differ')
    require(plan['config_absence'] == absent_configs(), 'plan config absence differs')
    receipt(plan['source_inventory'])
    receipt(plan['git_source_inventory'])


def validate_freeze(value):
    keys(value, ('schema', 'frame_id', 'plan', 'review', 'source_files', 'source_paths',
                 'source_snapshot', 'source17', 'controller_files', 'config_absence',
                 'git_source_inventory', 'old_before', 'lease', 'git_state'))
    require(value['schema'] == 'kle-dependency-resolver-freeze-v1'
            and value['frame_id'] == 'dependency-owned-resolver-attempt-01', 'freeze identity')
    plan = decode(receipt(value['plan']))
    require(value['plan'] == descriptor(FRAME / 'resolver-plan.json')
            and value['review'] == plan['review'] and value['old_before'] == plan['old_before']
            and value['source_snapshot'] == plan['source_inventory']
            and value['git_source_inventory'] == plan['git_source_inventory']
            and value['config_absence'] == plan['config_absence'], 'freeze/plan binding')
    names = {name for name in load(SOURCE_BEFORE)['files'] if name.endswith('Cargo.toml')}
    require(len(names) == 17 and set(value['source17']) == names, 'source17 set')
    for name, digest in value['source17'].items():
        require(sha(read(ROOT / name)) == digest, 'source17 changed')
    for name in CONTROLLERS:
        require(value['controller_files'].get('controller/' + name) == sha(read(FRAME / 'controller' / name)),
                'freeze controller bytes')
    receipt(value['source_paths'])
    receipt(value['lease'])


def validate_review(review):
    keys(review, ('schema', 'repo', 'release', 'parent_observation', 'old_before', 'old_manifests',
                  'manifest_after', 'implementation_files', 'tool_binaries', 'official_records',
                  'replacements', 'fixed_target', 'runtime_tools', 'git_source_inventory'))
    require(review['schema'] == 'kle-dependency-resolver-review-v1' and review['repo'] == str(ROOT)
            and review['release'] == '0.1.0' and review['fixed_target'] == TRIPLE, 'review identity')
    require(review['old_before']['sha256'] == OLD_LOCK and sha(receipt(review['old_before'])) == OLD_LOCK,
            'independent old before binding')
    require(review['old_before']['path'] != str(ROOT / 'Cargo.lock'), 'old before must be independently saved')
    historical = load(SOURCE_BEFORE)
    require(historical['files']['Cargo.lock'] == OLD_LOCK, 'historical before binding')
    observation = decode(receipt(review['parent_observation']))
    keys(observation, ('schema', 'observation_kind', 'recorded', 'observed_at', 'repo', 'head', 'branch',
                       'old_lock_sha256', 'old_lock_package_count', 'old_inventory', 'git_status', 'historical_before_observation'))
    require(observation['schema'] == 'kle-dependency-before-observation-v1'
            and observation['observation_kind'] == 'parent_assistant_tool_observation'
            and observation['recorded'] is True and observation['repo'] == str(ROOT)
            and observation['branch'] == 'release/v0.1.0' and observation['old_lock_sha256'] == OLD_LOCK
            and observation['old_lock_package_count'] == 724
            and observation['historical_before_observation'] == descriptor(SOURCE_BEFORE)
            and re.fullmatch('[0-9a-f]{40}', observation['head'])
            and git_raw('rev-parse', 'HEAD').decode().strip() == observation['head'], 'parent observation')
    require(git_raw('symbolic-ref', '--short', 'HEAD').decode().strip() == 'release/v0.1.0', 'release branch changed')
    require(isinstance(observation['observed_at'], str)
            and re.fullmatch(r'\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?Z', observation['observed_at']), 'observation UTC')
    for name in ('old_inventory', 'git_status', 'historical_before_observation'):
        receipt(observation[name])
    keys(review['old_manifests'], MANIFESTS)
    for name, desc in review['old_manifests'].items():
        require(sha(receipt(desc)) == historical['files'][name], 'old manifest history')
    require(review['manifest_after'] == MANIFESTS, 'reviewed manifest candidate')
    required = {str(p) for p in mandatory_files(copied=False)}
    require(required <= set(review['implementation_files']), 'review import/evidence closure incomplete')
    for path, digest in review['implementation_files'].items():
        require(sha(read(path)) == digest, 'unreviewed implementation bytes')
    keys(review['official_records'], KNOWN)
    old = package_map(receipt(review['old_before']))
    require(len(old) == 724, 'old package count')
    require(isinstance(review['replacements'], list) and len(review['replacements']) == 4, 'known replacements')
    for row in review['replacements']:
        keys(row, ('name', 'before_version', 'after_version', 'source', 'before_checksum', 'after_checksum'))
        name = row['name']
        require(name in KNOWN, 'unknown known replacement')
        previous, requested, checksum = KNOWN[name]
        require(row == dict(name=name, before_version=previous, after_version=requested,
                source=REGISTRY_SOURCE, before_checksum=old[(name, previous, REGISTRY_SOURCE)]['checksum'],
                after_checksum=checksum), 'known replacement differs')
        official_record(receipt(review['official_records'][name]), name, requested, checksum)
        official_record(receipt(review['official_records'][name]), name, previous,
                        old[(name, previous, REGISTRY_SOURCE)]['checksum'])
    require({r['name'] for r in review['replacements']} == set(KNOWN), 'duplicate known replacement')
    require(git_inventory(receipt(review['old_before'])) == decode(receipt(review['git_source_inventory'])), 'git cache not preauthenticated')
    require_cached_git(receipt(review['old_before']))
    require(set(review['runtime_tools']) == RUNTIME_TOOLS, 'runtime tool closure')
    verify_runtime_tools(review['runtime_tools'])
    registry_base()


def verify_runtime_tools(tools):
    import shutil
    require(Path(sys.executable).resolve() == PYTHON, 'unreviewed interpreter')
    require(not any(name in ('BASH_ENV', 'ENV') or name.startswith(('BASH_FUNC_', 'DYLD_', 'LD_'))
                    for name in os.environ), 'shell/loader injection environment unsupported')
    for name, desc in tools.items():
        actual = shutil.which(name)
        require(actual is not None and Path(actual).resolve() == Path(desc['path']), 'runtime tool resolution differs')
        receipt(desc)
    require((HOME / '.pyenv/versions/3.14.3/bin/python3').resolve() == PYTHON, 'legacy phase interpreter alias changed')


def prepare():
    review_path = FRAME / 'resolver-review.json'
    review = load(review_path)
    validate_review(review)
    for name in CONTROLLERS:
        source = OUT / 'controller' / name
        require(review['implementation_files'].get(str(source)) == sha(read(source)), 'unreviewed controller')
    (FRAME / 'controller').mkdir(mode=0o700)
    for name in CONTROLLERS:
        write(FRAME / 'controller' / name, read(OUT / 'controller' / name))
    write(FRAME / 'before.lock', receipt(review['old_before']))
    for name, digest in MANIFESTS.items():
        require(sha(read(ROOT / name)) == digest, 'manifest candidate not applied/reviewed')
    require(read(ROOT / 'Cargo.lock') == receipt(review['old_before']), 'before lock differs')
    source = source_universe()
    source_desc = dump(FRAME / 'source-snapshot.json', source)
    paths_desc = write(FRAME / 'source-paths.nul', b''.join(os.fsencode(p) + b'\0' for p in sorted(source)))
    git_desc = dump(FRAME / 'git-state.json', git_state())
    absence = absent_configs()
    lease = dump(FRAME / 'resolver-lease.json', dict(schema='kle-dependency-resolver-lease-v1',
                 frame_id='dependency-owned-resolver-attempt-01', state='active',
                 mutable_source='Cargo.lock', mutation_window='update-only'))
    plan = dict(schema='kle-dependency-resolver-plan-v1', repo=str(ROOT), output=str(OUT),
                frame_id='dependency-owned-resolver-attempt-01', review=descriptor(review_path),
                source_inventory=source_desc, config_absence=absence,
                git_source_inventory=review['git_source_inventory'], tool_binaries=review['tool_binaries'],
                manifest_after=MANIFESTS, old_before=review['old_before'], env_offline=fixed_env(),
                env_registry=fixed_env(True), target=TRIPLE,
                mutation=dict(path=str(ROOT / 'Cargo.lock'), window='update-only'), limits=LIMITS)
    validate_plan(plan, review)
    plan_desc = dump(FRAME / 'resolver-plan.json', plan)
    files = {str(p): sha(read(p)) for p in mandatory_files()}
    files.update({str(ROOT / name): digest for name, digest in MANIFESTS.items()})
    files.update(review['implementation_files'])
    for desc in [review['parent_observation'], review['old_before'], *review['old_manifests'].values(),
                 *review['official_records'].values(), *review['tool_binaries'].values(), *review['runtime_tools'].values()]:
        files[desc['path']] = sha(receipt(desc))
    require(str(ROOT / 'Cargo.lock') not in files, 'root lock must not be source-frozen')
    files[str(FRAME / 'before.lock')] = OLD_LOCK
    source17 = {name: sha(read(ROOT / name)) for name in load(SOURCE_BEFORE)['files'] if name.endswith('Cargo.toml')}
    require(len(source17) == 17, 'fixed source17 count')
    frozen_regular = {path: row['sha256'] for path, row in source.items() if row['kind'] == 'file'}
    frozen_regular.update(files)
    require(all(not any(c in path for c in '\n\r\\') for path in frozen_regular), 'unsupported hash escaping')
    write(OUT / 'source.sha256', ''.join(digest + '  ' + path + '\n'
          for path, digest in sorted(frozen_regular.items())).encode())
    dump(FRAME / 'resolver-freeze.json', dict(schema='kle-dependency-resolver-freeze-v1',
         frame_id=plan['frame_id'], plan=plan_desc, review=descriptor(review_path),
         source_files=files, source_paths=paths_desc, source_snapshot=source_desc,
         source17=source17,
         controller_files={'controller/' + name: sha(read(FRAME / 'controller' / name)) for name in CONTROLLERS},
         config_absence=absence, git_source_inventory=review['git_source_inventory'],
         old_before=review['old_before'], lease=lease, git_state=git_desc))
    (FRAME / 'scratch').mkdir(mode=0o700)
    (FRAME / 'guard-checkpoints').mkdir(mode=0o700)
    write(OUT / 'prepare.complete', b'prepared-unexecuted\n')


def verify_prepared():
    value = load(FRAME / 'resolver-freeze.json')
    validate_freeze(value)
    review = decode(receipt(value['review']))
    validate_review(review)
    plan = decode(receipt(value['plan']))
    validate_plan(plan, review)
    require(source_universe() == decode(receipt(value['source_snapshot'])), 'source universe changed')
    require(absent_configs() == value['config_absence'], 'config added')
    require(read(ROOT / 'Cargo.lock') == receipt(plan['old_before']), 'before mismatch')
    for path, digest in value['source_files'].items():
        require(sha(read(path)) == digest, 'frozen input drift')
    return value


def consume():
    value = verify_prepared()
    require(os.getpriority(os.PRIO_PROCESS, 0) >= 19, 'nice19 required')
    dump(FRAME / 'resolver-consumed.json', dict(schema='kle-dependency-resolver-consumed-v1',
         frame_id=value['frame_id'], run_id=uuid.uuid4().hex, repo=str(ROOT), frame=str(FRAME),
         freeze=descriptor(FRAME / 'resolver-freeze.json'), consumed_ns=time.monotonic_ns()))


def import_adapter(scope):
    # packageをimportする前に全import元のreview/freezeを照合する。
    scope.verify_sources_configs_plan()
    install_retained_imports(scope)
    from scripts.testing.git_object_sdk import msrv_adapter, msrv_capture_io
    require(Path(msrv_adapter.__file__) == ENGINE / 'msrv_adapter.py'
            and Path(msrv_capture_io.__file__) == ENGINE / 'msrv_capture_io.py', 'import escaped reviewed engine')
    # 内部の固定roleだけを共有captureへ接続し、commandや停止callbackは渡さない。
    def capture(argv, env, cwd, destination, checkpoint):
        role = scope.current_role
        require(role in ROLES and argv == fixed_commands()[role]
                and env == fixed_env(role in ('update', 'fetch')) and cwd == ROOT
                and destination == FRAME / role, 'private fixed capture arguments')
        sys.modules['_kle_dependency_resolver_guard'] = sys.modules[__name__]
        global _capture_scope
        _capture_scope = scope
        return msrv_capture_io._capture_resolver_process(role, checkpoint)
    return msrv_adapter, types.SimpleNamespace(_capture_process=capture)


_retained_imports = None
_capture_scope = None


class RetainedImports(importlib.abc.MetaPathFinder, importlib.abc.Loader):
    def __init__(self, sources, loader):
        self.sources, self.loader = sources, loader

    def find_spec(self, fullname, path=None, target=None):
        if fullname == 'scripts' or fullname.startswith('scripts.'):
            require(fullname in self.sources, 'import outside retained SDK closure: ' + fullname)
            source, raw, package = self.sources[fullname]
            spec = importlib.machinery.ModuleSpec(fullname, self, origin=str(source), is_package=package)
            if package:
                spec.submodule_search_locations = [str(source.parent)]
            return spec
        return None

    def create_module(self, spec):
        return None

    def exec_module(self, module):
        path, raw, package = self.sources[module.__name__]
        if raw is None:
            module.__path__ = [str(path.parent)]
            return
        self.loader(path, sha(raw), name=module.__name__,
                    package=module.__name__ if package else module.__name__.rpartition('.')[0], module=module)


def install_retained_imports(scope):
    global _retained_imports
    paths = {p for p in tree(ENGINE) if p.suffix == '.py'}
    paths.update(p for p in (ROOT / 'scripts/__init__.py', ROOT / 'scripts/testing/__init__.py') if p.exists())
    retained = {}
    for path in sorted(paths):
        raw = read(path)
        require(scope.review['implementation_files'].get(str(path))
                == scope.freeze_value['source_files'].get(str(path)) == sha(raw), 'unretained/unreviewed import: ' + str(path))
        retained[path] = raw
    # C1の同一raw実行helperを再利用し、package初期化を伴う通常importをしない。
    fixture = ENGINE / 'prefixedsupport/normal_entry_fixtures.py'
    syntax = ast.parse(retained[fixture])
    helper = next(n for n in syntax.body if isinstance(n, ast.FunctionDef) and n.name == 'authenticated_guard')
    context = dict(types=types, authenticated_bytes=lambda path, expected:
                   retained[path] if sha(retained[path]) == expected else invalid('source hash'))
    exec(compile(ast.Module(body=[helper], type_ignores=[]), str(fixture), 'exec', dont_inherit=True), context)
    sources = {}
    for path, raw in retained.items():
        parts = path.relative_to(ROOT).with_suffix('').parts
        package = parts[-1] == '__init__'
        name = '.'.join(parts[:-1] if package else parts)
        sources[name] = (path, raw, package)
    for name in ('scripts', 'scripts.testing', 'scripts.testing.git_object_sdk.controller'):
        sources.setdefault(name, (ROOT / name.replace('.', '/') / '__init__.py', None, True))
    if _retained_imports is not None:
        require(_retained_imports.sources == sources, 'retained import closure changed')
        return
    require(not any(n == 'scripts' or n.startswith('scripts.') for n in sys.modules), 'preloaded SDK/package is not authenticated')
    _retained_imports = RetainedImports(sources, context['authenticated_guard'])
    sys.meta_path.insert(0, _retained_imports)


def owned_module():
    # source/config/resource失敗でも、停止権限の旧固定helperだけを独立に認証する。
    path = FRAME / 'controller/owned_control.py'
    raw = read(path)
    require(sha(raw) == '7a7e3a70575b7705ce1cf871d1b758b0b5cd76b4ff6d3c652b30f3786065d671', 'owned helper changed')
    helper = types.ModuleType('resolver_owned_retained')
    helper.__file__, helper.__package__ = str(path), ''
    # C1 authenticated_guardと同じ認証済raw buffer実行。pyc/import loaderは使用しない。
    exec(compile(raw, str(path), 'exec', dont_inherit=True), helper.__dict__)
    return helper


def request_capture_stop():
    # collectorはwatcherの子ではないため旧stopを直接呼べない。元watcherへ固定要求だけを残す。
    require(_capture_scope is not None and _capture_scope.current_role in ROLES, 'no active fixed capture')
    return dump(OUT / 'resolver-capture-stop-request.json', dict(
        binding=_capture_scope.binding, role=_capture_scope.current_role,
        state='failed-awaiting-original-watcher-stop-and-reap'))


def authenticate_process(role, value, scope, directory, *, expected_pgid=None):
    keys(value, ('argv', 'env', 'cwd', 'pid', 'pgid', 'exit_code', 'completed', 'started_ns', 'finished_ns', 'stdout', 'stderr'))
    require(value['argv'] == fixed_commands()[role] and value['cwd'] == str(ROOT)
            and value['env'] == fixed_env(role in ('update', 'fetch'))
            and type(value['pid']) is int and value['pid'] > 1
            and type(value['pgid']) is int and value['pgid'] == (os.getpgrp() if expected_pgid is None else expected_pgid)
            and type(value['exit_code']) is int and value['exit_code'] == 0 and value['completed'] is True
            and type(value['started_ns']) is int and type(value['finished_ns']) is int
            and 0 < value['started_ns'] <= value['finished_ns'] <= time.time_ns(), 'real process binding/exit')
    for name in ('stdout', 'stderr'):
        require(value[name]['path'] == str(directory / (name + '.raw')), 'raw path differs')
        receipt(value[name])
    if role.endswith('version'):
        raw = receipt(value['stdout']).decode('utf-8')
        require(re.search(r'^release: 1\.99\.1$', raw, re.M)
                and re.search(r'^host: ' + re.escape(TRIPLE) + '$', raw, re.M), 'toolchain version/host')
    elif role.startswith('metadata-'):
        metadata = decode(receipt(value['stdout']))
        require(isinstance(metadata, dict) and metadata.get('version') == 1
                and isinstance(metadata.get('packages'), list) and isinstance(metadata.get('resolve'), dict), 'metadata graph missing')
    require(scope.binding['run_id'] == load(FRAME / 'resolver-consumed.json')['run_id'], 'run changed')


def update_wait_boundary(exit_code):
    # 実wait直後に先に窓を閉じる。失敗・absence・partialは再取得で候補化できない。
    scope = _capture_scope
    require(scope is not None and scope.current_role == 'update', 'no active update capture')
    dump(FRAME / 'lock-window-closed.json', dict(role='update', **scope.binding, exit_code=exit_code))
    if exit_code != 0:
        dump(FRAME / 'update-wait-failed.json', dict(binding=scope.binding, exit_code=exit_code))
        raise ValueError('update wait nonzero; no candidate')
    raw, info = retained_file(ROOT / 'Cargo.lock')
    after = write(FRAME / 'candidate.lock', raw)
    dump(FRAME / 'update-wait-boundary.json', dict(binding=scope.binding, exit_code=exit_code,
         after=after, actual_root_stat=info))


def capture_candidate(scope, process):
    boundary = load(FRAME / 'update-wait-boundary.json')
    require(boundary['binding'] == scope.binding and boundary['exit_code'] == 0,
            'update wait boundary missing/failed')
    require((FRAME / 'lock-window-closed.json').is_file(), 'update window not closed at wait')
    raw, info = receipt(boundary['after']), boundary['actual_root_stat']
    diff = whole_lock_diff(receipt(scope.plan['old_before']), raw)
    after = boundary['after']
    diff_desc = dump(FRAME / 'lock-diff.json', diff)
    current, current_info = retained_file(ROOT / 'Cargo.lock')
    require(current == raw and current_info == info, 'lock changed after wait capture')
    value = dict(schema='kle-dependency-resolver-lock-candidate-v1', **scope.binding,
                 before=scope.plan['old_before'], after=after, actual_root_stat=info,
                 update_process=process, lock_diff=diff_desc, candidate_only=True,
                 semantic_contract_satisfied=False, release_approved=False)
    dump(FRAME / 'updated-lock.json', value)
    return value


def collect():
    scope = Scope()
    adapter_module, io = import_adapter(scope)
    dump(FRAME / 'collection-started.json', dict(binding=scope.binding, roles=list(ROLES)))
    adapter = adapter_module.ResolverResourceAdapter(scope)
    processes = {}
    previous_end = 0
    for role in ROLES:
        scope.current_role = role
        directory = FRAME / role
        directory.mkdir(mode=0o700)
        adapter.checkpoint('role-enter', FRAME, scope.binding)
        if role == 'update':
            dump(FRAME / 'lock-window-open.json', dict(role='update', frame_id=scope.binding['frame_id'], run_id=scope.binding['run_id']))
        value = io._capture_process(fixed_commands()[role], fixed_env(role in ('update', 'fetch')),
                                   ROOT, directory, lambda phase: adapter.checkpoint(phase, FRAME, scope.binding))
        require(value == load(directory / 'process.json'), 'process raw reread differs')
        authenticate_process(role, value, scope, directory)
        require(value['started_ns'] >= previous_end, 'process sequence reversed')
        previous_end = value['finished_ns']
        processes[role] = descriptor(directory / 'process.json')
        if role == 'update':
            capture_candidate(scope, processes[role])
        scope.verify_lock_for_current_role()
        adapter.checkpoint('role-exit', FRAME, scope.binding)
    packages = [p for p in package_map(read(FRAME / 'candidate.lock')).values() if p.get('source') == REGISTRY_SOURCE]
    cache_dir = FRAME / 'registry-evidence'
    cache_dir.mkdir(mode=0o700)
    cache = dump(FRAME / 'registry-closure.json', dict(packages=registry_closure(packages, cache_dir)))
    changes = changed_registry_records(load(FRAME / 'lock-diff.json'), cache_dir)
    changes_desc = dump(FRAME / 'changed-registry-records.json', dict(schema='kle-resolver-changed-registry-v1', records=changes))
    adapter.checkpoint('registry-closure', FRAME, scope.binding)
    snapshot = dump(FRAME / 'source-snapshot-after.json', source_universe())
    checkpoints = [descriptor(p) for p in sorted((FRAME / 'guard-checkpoints').glob('*.json'))]
    dump(FRAME / 'resolver-receipt.json', dict(schema='kle-dependency-resolver-receipt-v1',
         **scope.binding, freeze=descriptor(FRAME / 'resolver-freeze.json'), plan=descriptor(FRAME / 'resolver-plan.json'),
         before=scope.plan['old_before'], candidate=descriptor(FRAME / 'updated-lock.json'),
         processes=processes, guard_checkpoints=checkpoints, registry_closure=cache, changed_registry=changes_desc,
         metadata_context=dict(target=TRIPLE, locked=True, offline=True, full_all_features=True,
                               target_all_features=False, no_deps=False), source_snapshot_after=snapshot,
         candidate_only=True, semantic_contract_satisfied=False, release_approved=False))


def partial(reason):
    raw_desc = info = snapshot = None
    error = None
    marker = None
    try:
        marker = load(FRAME / 'resolver-consumed.json')
    except (ValueError, OSError):
        pass
    phase = next((role for role in reversed(ROLES) if (FRAME / role).is_dir()), 'postflight')
    process = FRAME / phase / 'process.json'
    process_desc = None
    try:
        process_desc = descriptor(process) if process.is_file() else None
    except (ValueError, OSError) as exc:
        reason += '; process: ' + str(exc)
    try:
        raw = read(ROOT / 'Cargo.lock')
        info = lock_stat(ROOT / 'Cargo.lock')
        raw_desc = write(OUT / ('partial-' + uuid.uuid4().hex + '.lock'), raw)
    except (ValueError, OSError) as exc:
        error = type(exc).__name__ + ': ' + str(exc)
    try:
        snapshot = dump(OUT / ('partial-source-' + uuid.uuid4().hex + '.json'), source_universe())
    except (ValueError, OSError, subprocess.SubprocessError) as exc:
        reason += '; source: ' + str(exc)
    return dump(OUT / ('partial-failure-' + uuid.uuid4().hex + '.json'),
                dict(schema='kle-dependency-resolver-partial-v1',
                     frame_id=marker.get('frame_id') if marker else None,
                     run_id=marker.get('run_id') if marker else None,
                     phase=phase, reason=reason, process=process_desc, lock_raw=raw_desc,
                     lock_stat=info, lock_read_error=error, source_snapshot=snapshot,
                     recorded_at=datetime.datetime.now(datetime.timezone.utc).isoformat().replace('+00:00', 'Z')))


def sample_values(sample_id):
    require(isinstance(sample_id, str) and re.fullmatch(r'initial|prestart|final|loop-[1-9][0-9]*', sample_id),
            'fixed watcher sample id')
    values = load(OUT / 'samples' / (sample_id + '.stdout'))
    keys(values, ('sample_id', 'target_kib', 'free_kib', 'target_identity', 'registry_kib', 'registry_identity'))
    require(values['sample_id'] == sample_id, 'sample id differs')
    for key in ('target_kib', 'registry_kib', 'free_kib'):
        require(type(values[key]) is int and 0 <= values[key] <= sys.maxsize, 'sample numeric field')
    for key in ('target_identity', 'registry_identity'):
        token = values[key]
        require(isinstance(token, str) and (sample_id == 'initial' and token == 'absent'
                or re.fullmatch(r'(0|[1-9][0-9]{0,18}):(0|[1-9][0-9]{0,18})', token)), 'sample root identity')
    require(read(OUT / 'samples' / (sample_id + '.exit.txt')) == b'0\n', 'sample exit')
    if sample_id != 'initial':
        initial = load(OUT / 'samples/initial.stdout')
        growth = sum(max(0, values[k] - initial[k]) for k in ('target_kib', 'registry_kib'))
        require(growth <= 6291456, 'combined cache growth exceeds 6GiB')
    require(values['free_kib'] >= 12582912, 'free space below 12GiB')
    print(values['target_kib'], values['free_kib'], values['target_identity'],
          values['registry_kib'], values['registry_identity'])


def shell_postflight():
    require(not os.path.lexists(OUT / 'shell-cleanup-failed.txt'), 'shell cleanup failed')
    for name in ('shell-postflight-finalized.txt', 'postflight-exit.txt', 'exit.txt', 'stage-exit.txt'):
        require(read(OUT / name) == b'0\n', 'shell postflight not finalized successfully: ' + name)
    rows = read(OUT / 'postflight-summary.txt').decode('utf-8').splitlines()
    summary = pairs(row.split('=', 1) for row in rows)
    required = ('gate_exit', 'snapshot_exit', 'snapshot_compare_exit', 'frame_compare_exit',
                'output_compare_exit', 'lock_after_hash_exit', 'final_sample_exit', 'rust_scan_exit',
                'group_scan_exit', 'acceptance_compare_exit', 'summary_exit')
    keys(summary, (*required, 'scope_note', 'unrelated_rust_policy'))
    require(all(summary[key] == '0' for key in required), 'shell summary has failed component')
    require(summary['scope_note'] == 'Only narrow cargo/rustc/rustdoc process-name and recorded stage-group observations; no global descendant absence claim'
            and summary['unrelated_rust_policy'] == 'Observed separately; only owned stage-group absence is a postflight requirement', 'shell summary scope changed')
    require(read(OUT / 'remaining-stage-group.txt') == b'', 'shell owned group not absent')
    return {name: descriptor(OUT / name) for name in
            ('shell-postflight-finalized.txt', 'postflight-exit.txt', 'postflight-summary.txt',
             'exit.txt', 'stage-exit.txt', 'remaining-stage-group.txt', 'remaining-rust-processes.txt')}


def postflight():
    failure = None
    state = 'failed'
    closure = {}
    frame_id = run_id = stop_reason = None
    stage_exit = wait_exit = None
    source_compare = lock_integrity = last_sample = owned_postflight = stage_receipt = None
    shell_evidence = None
    try:
        shell_evidence = shell_postflight()
        scope = Scope()
        frame_id, run_id = scope.binding['frame_id'], scope.binding['run_id']
        scope.verify_lock_for_current_role()
        require((FRAME / 'updated-lock.json').exists(), 'no candidate')
        lock_integrity = dump(FRAME / 'lock-integrity.json', dict(
            candidate=descriptor(FRAME / 'updated-lock.json'), actual_root=descriptor(ROOT / 'Cargo.lock'),
            actual_root_stat=lock_stat(ROOT / 'Cargo.lock'), same_bytes_and_stat=True))
        require(read(OUT / 'stage-exit.txt') == read(OUT / 'exit.txt') == b'0\n', 'stage/wait failure')
        stage_exit = wait_exit = int(read(OUT / 'stage-exit.txt'))
        require(read(OUT / 'owned-reap.state') == b'done\n' and not (OUT / 'resource-stop.txt').exists(), 'owned stop/reap pending')
        post_paths = list(OUT.glob('owned-postflight-*.json'))
        posts = [load(p) for p in post_paths]
        require(len(posts) == 1 and posts[0]['state'] == 'done' and posts[0]['members'] == [], 'owned group absence missing')
        require(posts[0]['additional_kill_performed'] is False, 'additional signal authority forbidden')
        owned_postflight = descriptor(post_paths[0])
        for path in ('owned-completion.json', 'owned-ack.json', 'owned-anchor-release.json'):
            safe(OUT / path)
        claim = load(OUT / 'owned-bootstrap.json')
        completion = load(OUT / 'owned-completion.json')
        ack = load(OUT / 'owned-ack.json')
        release = load(OUT / 'owned-anchor-release.json')
        require(completion['nonce'] == ack['nonce'] == claim['nonce']
                and completion['exit_code'] == release['exit_code'] == 0 and ack['state'] == 'release'
                and ack['completion_sha256'] == sha(read(OUT / 'owned-completion.json'))
                and release['released_ns'] >= ack['ack_ns'] > completion['completed_ns'], 'owned completion/ack/release closure')
        receipt_value = load(FRAME / 'resolver-receipt.json')
        stage_receipt = descriptor(FRAME / 'resolver-receipt.json')
        keys(receipt_value, ('schema', 'frame_id', 'run_id', 'controller_sha256', 'freeze', 'plan',
                            'before', 'candidate', 'processes', 'guard_checkpoints', 'registry_closure',
                            'changed_registry', 'metadata_context', 'source_snapshot_after',
                            'candidate_only', 'semantic_contract_satisfied', 'release_approved'))
        require(receipt_value['schema'] == 'kle-dependency-resolver-receipt-v1'
                and receipt_value['candidate_only'] is True
                and receipt_value['semantic_contract_satisfied'] is False
                and receipt_value['release_approved'] is False
                and all(receipt_value[k] == scope.binding[k] for k in scope.binding)
                and receipt_value['freeze'] == descriptor(FRAME / 'resolver-freeze.json')
                and receipt_value['plan'] == descriptor(FRAME / 'resolver-plan.json')
                and receipt_value['before'] == scope.plan['old_before']
                and receipt_value['candidate'] == descriptor(FRAME / 'updated-lock.json')
                and receipt_value['metadata_context'] == dict(target=TRIPLE, locked=True, offline=True,
                    full_all_features=True, target_all_features=False, no_deps=False), 'stage receipt schema/phase binding')
        require(receipt_value['run_id'] == scope.binding['run_id'] and set(receipt_value['processes']) == set(ROLES), 'receipt binding')
        module, _io = import_adapter(scope)
        initial = load(OUT / 'samples/initial.stdout')
        final = load(OUT / 'samples/final.stdout')
        module.resolver_sample_values(initial, final)
        last_sample, _last = module.sample_bundle(OUT, 'final', FRAME / 'final-sample.json', resolver=True)
        require(read(OUT / 'samples/final.exit.txt') == b'0\n', 'final sample failed')
        for path in OUT.glob('samples/final-*.json'):
            record = load(path)
            require(record['ended_monotonic'] * 10 ** 9 <= module.seconds_ns(read(OUT / 'deadline.stdout').decode().strip()), 'final sample beyond original deadline')
        previous_end = 0
        for role in ROLES:
            value = decode(receipt(receipt_value['processes'][role]))
            authenticate_process(role, value, scope, FRAME / role, expected_pgid=claim['timeout']['pgid'])
            require(value['started_ns'] >= previous_end, 'postflight process sequence reversed')
            previous_end = value['finished_ns']
        cache = decode(receipt(receipt_value['registry_closure']))
        from scripts.testing.git_object_sdk import msrv_capture_context as context
        for package in cache['packages']:
            receipt(package['index'])
            receipt(package['archive'])
            source = REGISTRY / 'src/index.crates.io-1949cf8c6b5b557f' / (package['name'] + '-' + package['version'])
            _relative, observed = context.registry_inventory(source, Path(package['archive']['path']), package['checksum'])
            require(observed == package['files'], 'registry source changed after collection')
        dump(FRAME / 'lease-closed.json', dict(binding=scope.binding, state='closed'))
        actual_source = dump(FRAME / 'postflight-source-snapshot.json', source_universe())
        require(receipt(actual_source) == receipt(scope.freeze_value['source_snapshot']), 'source compare differs')
        source_compare = dump(FRAME / 'source-compare.json', dict(
            before=scope.freeze_value['source_snapshot'], after=actual_source, equal=True))
        closure = {str(p): sha(read(p)) for p in tree(OUT)
                   if p.name not in ('index.json', 'watcher-context.json') and not p.name.startswith('.owned-')}
        from scripts.testing.git_object_sdk import msrv_files
        closure.update(msrv_files.closure(receipt_value))
        state = 'resolved_candidate'
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as exc:
        stop_reason = str(exc)
        failure = partial(stop_reason)
        if (OUT / 'resource-stop.txt').is_file():
            stop_reason = read(OUT / 'resource-stop.txt').decode('utf-8').strip() + ': ' + stop_reason
            if 'KRR' in stop_reason or 'foreign' in stop_reason:
                state = 'yielded'
        if (OUT / 'owned-reap.state').is_file() and read(OUT / 'owned-reap.state') != b'done\n':
            state = 'pending_reap'
    dump(OUT / 'resolver-postflight.json', dict(schema='kle-dependency-resolver-postflight-v1',
         frame_id=frame_id, run_id=run_id, state=state, stop_reason=stop_reason,
         stage_exit=stage_exit, wait_exit=wait_exit, source_compare=source_compare,
         lock_integrity=lock_integrity, last_sample=last_sample, owned_postflight=owned_postflight,
         stage_receipt=stage_receipt, closure=closure, partial_failure=failure,
         shell_postflight=shell_evidence,
         semantic_contract_satisfied=False, release_approved=False))
    require(state == 'resolved_candidate', 'resolver postflight failed')


def watcher_budget():
    # 新しい gtimeout group を作らず、watcher 補助処理自体の有限予算を守る。
    def expired(number, frame):
        raise TimeoutError("watcher receipt helper exceeded one-second budget")
    alarm.signal(alarm.SIGALRM, expired)
    alarm.setitimer(alarm.ITIMER_REAL, 1)


def main(argv=None):
    parser = argparse.ArgumentParser()
    parser.add_argument('operation', choices=('prepare', 'verify', 'consume-run', 'collect', 'publish-resource',
        'wait-ready', 'postflight', 'partial', 'snapshot', 'compare', 'check-priority', 'sample-values',
        'bootstrap-owned', 'stop-owned', 'interrupt-owned', 'ack-owned', 'postflight-owned'))
    parser.add_argument('--frame', type=Path, default=FRAME)
    parser.add_argument('--repo', type=Path, default=ROOT)
    parser.add_argument('--output', type=Path)
    parser.add_argument('--baseline', type=Path)
    parser.add_argument('--timeout-pid', type=int)
    parser.add_argument('--sample-id')
    args = parser.parse_args(argv)
    require(args.frame == FRAME and args.repo == ROOT, 'no arbitrary frame/repo')
    require((args.output is None or args.operation == 'snapshot')
            and (args.baseline is None or args.operation == 'compare')
            and (args.timeout_pid is None or args.operation == 'bootstrap-owned')
            and (args.sample_id is None or args.operation == 'sample-values'), 'cross-operation option')
    if args.operation.endswith('-owned'):
        # 意味検査失敗後も、停止は元の認証済timeoutだけへdispatchする。
        owned = owned_module()
        if args.operation == 'bootstrap-owned':
            owned.bootstrap(OUT, args.timeout_pid)
            return
        if args.operation == 'ack-owned':
            raise SystemExit(owned.acknowledge(OUT))
        if args.operation == 'postflight-owned':
            raise SystemExit(owned.postflight(OUT))
        raise SystemExit(owned.stop(OUT, args.operation == 'interrupt-owned'))
    if args.operation == 'sample-values':
        sample_values(args.sample_id)
    elif args.operation == 'check-priority':
        require(os.getpriority(os.PRIO_PROCESS, 0) >= 19, 'nice19 required')
    elif args.operation == 'prepare':
        prepare()
    elif args.operation == 'verify':
        verify_prepared()
    elif args.operation == 'consume-run':
        consume()
    elif args.operation == 'collect':
        try:
            collect()
        except BaseException as exc:
            partial(str(exc))
            raise
    elif args.operation in ('publish-resource', 'wait-ready'):
        if args.operation == 'publish-resource':
            watcher_budget()
        scope = Scope()
        module, _io = import_adapter(scope)
        if args.operation == 'publish-resource':
            module.resolver_publish_resource(scope)
        else:
            module.resolver_wait_ready(scope)
    elif args.operation == 'snapshot':
        require(args.output == OUT / 'fresh-start.json', 'fixed snapshot path')
        dump(args.output, verify_prepared())
    elif args.operation == 'compare':
        require(args.baseline == OUT / 'fresh-start.json', 'fixed baseline')
        if (FRAME / 'resolver-consumed.json').exists():
            Scope()
        else:
            require(load(args.baseline) == verify_prepared(), 'prepared freeze changed')
    elif args.operation == 'partial':
        partial('watcher exit cleanup')
    else:
        postflight()


if __name__ == '__main__':
    try:
        try:
            main()
        except TimeoutError:
            raise
        except (ValueError, OSError, KeyError, TypeError, subprocess.SubprocessError) as error:
            print('resolver failed: ' + str(error), file=sys.stderr)
            raise SystemExit(1)
    except TimeoutError:
        # 単発alarm消費後は、失敗出力や終了時flushでもwatcherを待たせない。
        os._exit(1)
