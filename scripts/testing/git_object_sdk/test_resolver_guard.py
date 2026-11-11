"""HOST unit data only. No E2E, ownership, Cargo, registry, or provenance claim."""

import ast
import base64
import copy
import contextlib
import io
import hashlib
import importlib
import importlib.util
import marshal
import struct
import json
import os
from pathlib import Path
import sys
import tempfile
import types
import unittest
from unittest.mock import patch

from .prefixedsupport import resolver_normal_fixtures as fixtures

G = M = F = A = IO = POST = SOURCE = BASE = None


class ResolverCase(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        global G, M, F, A, IO, POST, SOURCE, BASE
        cls.fixture = fixtures.ResolverFixture(__file__)
        cls.addClassCleanup(cls.fixture.close)
        G, M, F, A, IO = (cls.fixture.guard, cls.fixture.measure, cls.fixture.files,
                          cls.fixture.adapter, cls.fixture.io)
        POST, SOURCE, BASE = cls.fixture.post, cls.fixture.sdk, cls.fixture.run

    def setUp(self):
        self.fixture.configure_case(self)


def module(name, path):
    raise AssertionError('module loading belongs to class setup')



def prohibited(*_args, **_kwargs):
    raise AssertionError('HOST unit suite forbids real subprocess/native/network')


def lock(packages):
    lines = ['version = 4']
    for package in packages:
        lines.append('[[package]]')
        for key, value in package.items():
            lines.append(key + ' = ' + json.dumps(value))
    return ('\n'.join(lines) + '\n').encode()


def packages(after=False):
    return [dict(name=name, version=row[1 if after else 0], source=G.REGISTRY_SOURCE,
                 checksum=row[2] if after else 'a' * 64)
            for name, row in G.KNOWN.items()]


class Files(ResolverCase):
    def setUp(self):
        super().setUp()
        scratch = BASE / 'tests/scratch'
        scratch.mkdir(parents=True, exist_ok=True)
        self.path = Path(tempfile.mkdtemp(prefix=self._testMethodName + '-', dir=scratch))

    def file(self, name, raw=b'unit fixture'):
        path = self.path / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(raw)
        return path


class SchemaTests(Files):
    def test_duplicate(self):
        with self.assertRaises(ValueError):
            G.decode(b'{"a":1,"a":2}')

    def test_nonfinite(self):
        for case, token in ((0, b'NaN'), (1, b'Infinity'), (2, b'-Infinity'), (3, b'1e9999')):
            with self.subTest(case=case), self.assertRaises(ValueError):
                G.decode(token)

    def test_integer_overflow(self):
        with self.assertRaises(ValueError):
            G.decode(str(2 ** 64).encode())

    def test_depth(self):
        with self.assertRaises(ValueError):
            G.decode(b'[' * 34 + b'0' + b']' * 34)

    def test_json_byte_cap(self):
        with self.assertRaises(ValueError):
            G.decode(b' ' * (G.JSON_CAP + 1))

    def test_descriptor_extra_key(self):
        with self.assertRaises(ValueError):
            G.receipt(dict(path=str(self.file('x')), sha256='a' * 64, approved=True))

    def test_descriptor_same_bytes(self):
        path = self.file('raw')
        desc = G.descriptor(path)
        self.assertEqual(G.receipt(desc), b'unit fixture')
        path.write_bytes(b'changed')
        with self.assertRaises(ValueError):
            G.receipt(desc)

    def test_symlink(self):
        target = self.file('real')
        alias = self.path / 'alias'
        alias.symlink_to(target)
        with self.assertRaises(ValueError):
            G.read(alias)

    def test_parent_symlink(self):
        directory = self.path / 'real'
        directory.mkdir()
        (directory / 'x').write_bytes(b'x')
        alias = self.path / 'link'
        alias.symlink_to(directory, target_is_directory=True)
        with self.assertRaises(ValueError):
            G.read(alias / 'x')

    def test_exclusive_write(self):
        path = self.path / 'receipt.json'
        G.dump(path, dict(actual=False))
        with self.assertRaises(FileExistsError):
            G.dump(path, dict(actual=True))

    def test_access_time_is_not_content_mutation(self):
        path = self.file('access-time')
        os.utime(path, ns=(1, path.stat().st_mtime_ns))
        before = G.file_identity(path.stat())
        self.assertEqual(G.read(path), b'unit fixture')
        self.assertEqual(G.file_identity(path.stat()), before)

    def test_nul(self):
        self.assertEqual(G.nul(b'a\0b\0'), [b'a', b'b'])
        for case, raw in ((0, b'a'), (1, b'a\0a\0'), (2, b'\0')):
            with self.subTest(case=case), self.assertRaises(ValueError):
                G.nul(raw)

    def test_object_extra(self):
        with self.assertRaises(ValueError):
            G.keys(dict(a=1, skip=True), ('a',))


class CommandsTests(ResolverCase):
    def setUp(self):
        self.review_data = None
        self.review_desc = dict(path=str(G.FRAME / 'resolver-review.json'), sha256='b' * 64)
        p1 = patch.object(G, 'descriptor', return_value=self.review_desc)
        p2 = patch.object(G, 'receipt', side_effect=lambda desc: json.dumps(self.review_data if desc == self.review_desc else {}).encode())
        p3 = patch.object(G, 'absent_configs', return_value=[])
        for item in (p1, p2, p3):
            item.start()
            self.addCleanup(item.stop)

    def plan(self):
        old = dict(path=str(G.FRAME / 'before.lock'), sha256=G.OLD_LOCK)
        tools = {name: dict(path=str(path), sha256='a' * 64) for name, path in
                 dict(cargo=G.TOOLCHAIN / 'cargo', rustc=G.TOOLCHAIN / 'rustc', python=G.PYTHON).items()}
        review = dict(manifest_after=G.MANIFESTS, old_before=old, tool_binaries=tools)
        plan = dict(schema='kle-dependency-resolver-plan-v1', repo=str(G.ROOT), output=str(G.OUT),
                    frame_id='unit-data', review=self.review_desc, source_inventory={}, config_absence=[],
                    git_source_inventory={}, tool_binaries=tools, manifest_after=G.MANIFESTS,
                    old_before=old, env_offline=G.fixed_env(), env_registry=G.fixed_env(True),
                    target=G.TRIPLE, mutation=dict(path=str(G.ROOT / 'Cargo.lock'), window='update-only'),
                    limits=G.LIMITS.copy())
        self.review_data = review
        return plan, review

    def test_fixed_six(self):
        self.assertEqual(tuple(G.fixed_commands()), G.ROLES)
        self.assertEqual(len(G.ROLES), 6)

    def test_update_whole_lock(self):
        command = G.fixed_commands()['update']
        self.assertEqual(command, [str(G.TOOLCHAIN / 'cargo'), 'update', '--manifest-path', str(G.ROOT / 'Cargo.toml')])
        self.assertNotIn('-p', command)
        self.assertNotIn('--precise', command)

    def test_fetch_locked_online_only(self):
        self.assertIn('--locked', G.fixed_commands()['fetch'])
        self.assertEqual(G.fixed_env(True)['CARGO_NET_OFFLINE'], 'false')
        self.assertNotIn('CARGO_HOME', G.fixed_env(True))
        self.assertEqual({k for k in G.fixed_env() if G.fixed_env()[k] != G.fixed_env(True)[k]}, {'CARGO_NET_OFFLINE'})

    def test_dual_metadata(self):
        commands = G.fixed_commands()
        for name in ('metadata-full', 'metadata-target'):
            self.assertIn('--locked', commands[name])
            self.assertIn('--offline', commands[name])
            self.assertNotIn('--no-deps', commands[name])
        self.assertIn('--all-features', commands['metadata-full'])
        self.assertNotIn('--all-features', commands['metadata-target'])
        self.assertEqual(commands['metadata-target'][-2:], ['--filter-platform', G.TRIPLE])

    def test_valid_before_only_plan(self):
        plan, review = self.plan()
        G.validate_plan(plan, review)
        self.assertFalse(any('after' in name or 'stack' in name for name in plan if name != 'manifest_after'))

    def test_no_command_or_mode_or_approval_backdoor(self):
        for name in ('argv', 'command', 'cwd', 'mode', 'skip', 'force', 'after_lock', 'stack_v4', 'approved_union'):
            plan, review = self.plan()
            plan[name] = 'anything'
            with self.subTest(name=name), self.assertRaises(ValueError):
                G.validate_plan(plan, review)

    def test_fixed_values(self):
        for key, value in (('repo', '/tmp'), ('output', '/tmp'), ('target', 'other')):
            plan, review = self.plan()
            plan[key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                G.validate_plan(plan, review)

    def test_limits_no_waiver(self):
        for name in ('free_floor_kib', 'growth_cap_kib', 'timeout_seconds', 'kill_grace_seconds',
                     'sample_seconds', 'foreign_seconds', 'nice_min', 'jobs', 'rust_test_threads', 'rayon_threads'):
            plan, review = self.plan()
            plan['limits'] = dict(G.LIMITS, **{name: 0})
            with self.subTest(name=name), self.assertRaises(ValueError):
                G.validate_plan(plan, review)

    def test_boolean_is_not_integer(self):
        plan, review = self.plan()
        plan['limits']['jobs'] = True
        with self.assertRaises(ValueError):
            G.validate_plan(plan, review)

    def test_env_no_proxy_wrapper_token(self):
        for name in ('HTTPS_PROXY', 'RUSTC_WRAPPER', 'CARGO_REGISTRIES_CRATES_IO_TOKEN', 'CARGO_HOME'):
            plan, review = self.plan()
            plan['env_registry'][name] = 'unit-data'
            with self.subTest(name=name), self.assertRaises(ValueError):
                G.validate_plan(plan, review)


class DiffTests(ResolverCase):
    def diff(self, extra_before=(), extra_after=()):
        return G.whole_lock_diff(lock(packages() + list(extra_before)), lock(packages(True) + list(extra_after)))

    def registry(self, version='1.0.0', name='fifth'):
        return dict(name=name, version=version, source=G.REGISTRY_SOURCE, checksum='b' * 64)

    def test_known_four_exact(self):
        value = self.diff()
        self.assertEqual(len(value['known_replacements']), 4)
        self.assertTrue(value['candidate_only'])
        self.assertFalse(value['release_approved'])

    def test_fifth_registry_change_is_provisional_not_rejected(self):
        value = self.diff([self.registry()], [self.registry('1.0.1')])
        self.assertEqual(len(value['changed_registry']), 10)
        self.assertEqual(value['before_package_count'], 5)
        self.assertEqual(value['after_package_count'], 5)

    def test_added_removed_registry(self):
        value = self.diff([self.registry(name='removed')], [self.registry(name='added')])
        self.assertTrue(any(r['before'] is None for r in value['changes']))
        self.assertTrue(any(r['after'] is None for r in value['changes']))

    def test_registry_edge_change_retained(self):
        old, new = self.registry(), dict(self.registry(), dependencies=['other'])
        value = self.diff([old], [new])
        row = next(row for row in value['changes'] if row['identity'][0] == 'fifth')
        self.assertNotEqual(row['before'], row['after'])

    def test_git_rev_change_rejected(self):
        old = dict(name='git-fixture', version='1.0.0', source='git+https://example.invalid/x#' + 'a' * 40)
        new = dict(old, source='git+https://example.invalid/x#' + 'b' * 40)
        with self.assertRaises(ValueError):
            self.diff([old], [new])

    def test_git_edges_change_rejected(self):
        old = dict(name='git-fixture', version='1.0.0', source='git+https://example.invalid/x#' + 'a' * 40)
        with self.assertRaises(ValueError):
            self.diff([old], [dict(old, dependencies=['changed'])])

    def test_other_registry_rejected(self):
        with self.assertRaises(ValueError):
            self.diff([], [dict(self.registry(), source='registry+https://example.invalid/index')])

    def test_known_checksum_version_missing_duplicate(self):
        for kind in ('checksum', 'version', 'missing', 'duplicate'):
            new = packages(True)
            if kind == 'checksum':
                new[0]['checksum'] = 'b' * 64
            elif kind == 'version':
                new[0]['version'] = '9.0.0'
            elif kind == 'missing':
                new.pop()
            else:
                new.append(new[0].copy())
            with self.subTest(kind=kind), self.assertRaises(ValueError):
                G.whole_lock_diff(lock(packages()), lock(new))

    def test_duplicate_edge(self):
        with self.assertRaises(ValueError):
            G.package_map(lock([dict(self.registry(), dependencies=['x', 'x'])]))

    def test_partial_invalid_lock(self):
        for case, raw in ((0, b''), (1, b'[[package]]'), (2, b'version=4\npackage = true')):
            with self.subTest(case=case), self.assertRaises((ValueError, TypeError)):
                G.package_map(raw)

    def test_official_record(self):
        row = dict(name='fifth', vers='1.0.0', cksum='a' * 64, yanked=False)
        self.assertEqual(G.official_record(json.dumps(row).encode(), 'fifth', '1.0.0', 'a' * 64), row)
        for changed in (dict(row, yanked=True), dict(row, cksum='b' * 64)):
            with self.assertRaises(ValueError):
                G.official_record(json.dumps(changed).encode(), 'fifth', '1.0.0', 'a' * 64)

    def test_sparse_cache_parsing(self):
        raw = b'\x03\x02\0etag:fixture\0' + b'1.0.0\0' + json.dumps(dict(name='fixture', vers='1.0.0')).encode() + b'\0'
        self.assertEqual(G.sparse_records(raw), [dict(name='fixture', vers='1.0.0')])


class WindowTests(Files):
    def setUp(self):
        super().setUp()
        self.root = self.path / 'repo'
        self.frame = self.path / 'frame'
        self.root.mkdir()
        self.frame.mkdir()
        self.old = self.file('before.lock', lock(packages()))
        (self.root / 'Cargo.lock').write_bytes(self.old.read_bytes())
        self.scope = G.Scope.__new__(G.Scope)
        self.scope.plan = dict(old_before=G.descriptor(self.old), frame_id='fixture')
        self.scope.binding = dict(frame_id='fixture', run_id='b' * 32, controller_sha256='c' * 64)
        self.patches = [patch.object(G, 'ROOT', self.root), patch.object(G, 'FRAME', self.frame)]
        for item in self.patches:
            item.start()
            self.addCleanup(item.stop)

    def open(self):
        G.dump(self.frame / 'lock-window-open.json', dict(role='update', frame_id='fixture', run_id='b' * 32))

    def test_before_only_no_after_contract(self):
        self.scope.verify_lock_for_current_role()
        self.assertFalse((self.frame / 'candidate.lock').exists())

    def test_before_changed_rejected(self):
        (self.root / 'Cargo.lock').write_bytes(b'changed')
        with self.assertRaises(ValueError):
            self.scope.verify_lock_for_current_role()

    def test_update_window_allows_partial_or_absent(self):
        self.open()
        (self.root / 'Cargo.lock').write_bytes(b'partial')
        self.scope.verify_lock_for_current_role()
        (self.root / 'Cargo.lock').rename(self.root / 'unit-moved-lock')
        self.scope.verify_lock_for_current_role()

    def test_closed_invalid_window_rejected(self):
        self.open()
        G.dump(self.frame / 'lock-window-closed.json', {})
        with self.assertRaises(ValueError):
            self.scope.verify_lock_for_current_role()

    def test_wrong_run_window_rejected(self):
        G.dump(self.frame / 'lock-window-open.json', dict(role='update', frame_id='fixture', run_id='wrong'))
        with self.assertRaises(ValueError):
            self.scope.verify_lock_for_current_role()

    def candidate(self):
        path = self.root / 'Cargo.lock'
        path.write_bytes(lock(packages(True)))
        self.after = self.file('candidate.lock', path.read_bytes())
        diff = G.dump(self.frame / 'lock-diff.json', G.whole_lock_diff(self.old.read_bytes(), path.read_bytes()))
        G.dump(self.frame / 'updated-lock.json', dict(schema='kle-dependency-resolver-lock-candidate-v1',
            **self.scope.binding, before=G.descriptor(self.old), after=G.descriptor(self.after),
            actual_root_stat=G.lock_stat(path), lock_diff=diff, update_process={},
            candidate_only=True, semantic_contract_satisfied=False, release_approved=False))

    def test_fetch_metadata_lock_immutable(self):
        self.candidate()
        self.scope.verify_lock_for_current_role()
        (self.root / 'Cargo.lock').write_bytes(b'new data')
        with self.assertRaises(ValueError):
            self.scope.verify_lock_for_current_role()

    def test_identical_bytes_different_inode_rejected(self):
        self.candidate()
        path = self.root / 'Cargo.lock'
        replacement = self.file('new-lock', path.read_bytes())
        replacement.replace(path)
        with self.assertRaises(ValueError):
            self.scope.verify_lock_for_current_role()

    def test_source_set_deleted_type_added(self):
        source = self.root / 'manifest.toml'
        source.write_bytes(b'unit-data')
        def listing(*args):
            return b'' if '--deleted' in args else b'manifest.toml\0'
        with patch.object(G, 'git_raw', side_effect=listing):
            before = G.source_universe()
            source.write_bytes(b'new-unit-data')
            self.assertNotEqual(before, G.source_universe())
            source.rename(self.root / 'moved.toml')
            source.mkdir()
            with self.assertRaises(ValueError):
                G.source_universe()
        with patch.object(G, 'git_raw', return_value=b'../escape\0'), self.assertRaises(ValueError):
            G.source_universe()

    def test_config_created_rejected(self):
        cfg = self.path / 'config.toml'
        with patch.object(G, 'config_paths', return_value=[cfg]):
            self.assertEqual(G.absent_configs(), [dict(path=str(cfg), state='absent')])
            cfg.write_bytes(b'unit-data')
            with self.assertRaises(ValueError):
                G.absent_configs()


class MeasureTests(ResolverCase):
    def test_two_roots_single_du_parser(self):
        roots = [M.TARGET, M.REGISTRY]
        raw = b''.join(str(n).encode() + b'\t' + str(p).encode() + b'\n' for n, p in zip((3, 7), roots))
        self.assertEqual(M.parse_resolver_du(raw, roots), [3, 7])
        for invalid in (raw + raw, raw.replace(b'3\t', b'-1\t'), raw.splitlines()[1] + b'\n'):
            with self.assertRaises(M.MeasurementError):
                M.parse_resolver_du(invalid, roots)

    def test_single_du_fixed_in_source(self):
        source = (POST / 'controller/measure.py').read_text()
        self.assertIn('("du", "-sk", *map(str, roots))', source)
        self.assertIn('require_within_deadlines(end, original)', source)
        self.assertEqual(M.SAMPLE_BUDGET_SECONDS, 1)
        self.assertEqual(M.MAX_DU_ATTEMPTS, 3)

    def sample(self, target=10, registry=20, free=12582912, sample_id='initial'):
        return dict(sample_id=sample_id, target_kib=target, registry_kib=registry,
                    free_kib=free, target_identity='1:2', registry_identity='1:3')

    def growth(self, initial, latest):
        fake = types.ModuleType('candidate_unit_package.acceptance')
        fake.ROOT = G.ROOT
        info = types.SimpleNamespace(st_dev=1, st_ino=2)
        registry_info = types.SimpleNamespace(st_dev=1, st_ino=3)
        def safe_data(path, directory=False):
            return types.SimpleNamespace(stat=lambda: registry_info if str(path).endswith('/registry') else info)
        with patch.dict(sys.modules, {'candidate_unit_package.acceptance': fake}), patch.object(F, 'safe', side_effect=safe_data), patch.object(Path, 'stat', return_value=info):
            return A.resolver_sample_values(initial, latest)

    def test_combined_growth(self):
        self.assertEqual(self.growth(self.sample(), self.sample(target=11, registry=22)), 3)

    def test_decrease_cannot_offset_other_root_growth(self):
        with self.assertRaises(ValueError):
            self.growth(self.sample(target=9000000), self.sample(target=0, registry=6291477))

    def test_registry_only_over_cap(self):
        with self.assertRaises(ValueError):
            self.growth(self.sample(), self.sample(registry=6291477))

    def test_target_only_over_cap(self):
        with self.assertRaises(ValueError):
            self.growth(self.sample(), self.sample(target=6291467))

    def test_floor_and_unknown_bool_rejected(self):
        for latest in (self.sample(free=12582911), self.sample(target=True)):
            with self.assertRaises(ValueError):
                self.growth(self.sample(), latest)

    def test_root_identity_swap_rejected(self):
        with self.assertRaises(ValueError):
            self.growth(self.sample(), dict(self.sample(), registry_identity='1:99'))

    def test_initial_absence_zero_only(self):
        with self.assertRaises(ValueError):
            self.growth(dict(self.sample(), registry_identity='absent'), self.sample())

    def test_resolver_native_record_raw_binding(self):
        value = self.sample()
        du = b'10\t' + str(M.TARGET).encode() + b'\n20\t' + str(M.REGISTRY).encode() + b'\n'
        df = b'Filesystem 1024-blocks Used Available Capacity Mounted on\ndev 99999999 0 12582912 1% /\n'
        def record(kind, raw):
            return dict(kind=kind, accepted=True, exit_code=0, stdout_b64=base64.b64encode(raw).decode(),
                        command=['df', '-k', '.'] if kind == 'df' else ['du', '-sk', str(M.TARGET), str(M.REGISTRY)],
                        started_monotonic=1, ended_monotonic=1.5)
        rows = [record('du', du), record('registry-du', du), record('df', df), record('resolver-du', du)]
        A.resolver_sample_records(rows, value)
        with self.assertRaises(ValueError):
            A.resolver_sample_records(rows, dict(value, registry_kib=21))
        with self.assertRaises(ValueError):
            A.resolver_sample_records(rows[:2], value)


class ProcessUnitDataTests(Files):
    def value(self, role='update'):
        stdout = self.file('stdout.raw', b'unit-data')
        stderr = self.file('stderr.raw', b'')
        value = dict(argv=G.fixed_commands()[role], env=G.fixed_env(role in ('update', 'fetch')),
                     cwd=str(G.ROOT), pid=123, pgid=os.getpgrp(), exit_code=0, completed=True,
                     started_ns=1, finished_ns=2, stdout=G.descriptor(stdout), stderr=G.descriptor(stderr))
        scope = types.SimpleNamespace(binding={'run_id': 'unit-data'})
        return value, scope

    def test_process_fixture_authentication_not_provenance(self):
        value, scope = self.value()
        with patch.object(G, 'load', return_value={'run_id': 'unit-data'}):
            G.authenticate_process('update', value, scope, self.path)

    def test_nonzero_incomplete_wrong_command_env_cwd_group(self):
        mutations = dict(exit_code=1, completed=False, argv=['arbitrary'], env={}, cwd='/tmp',
                         pgid=os.getpgrp() + 1, pid=True, finished_ns=0)
        for key in ('exit_code', 'completed', 'argv', 'env', 'cwd', 'pgid', 'pid', 'finished_ns'):
            changed = mutations[key]
            value, scope = self.value() if not (self.path / 'stdout.raw').exists() else self.cached
            self.cached = (value, scope)
            with self.subTest(key=key), self.assertRaises(ValueError):
                G.authenticate_process('update', dict(value, **{key: changed}), scope, self.path)

    def test_real_capture_is_callable_fixed_path_not_fixture_executable(self):
        tree = ast.parse((POST / 'controller/resolver_guard.py').read_text())
        collect = next(n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == 'collect')
        calls = [n for n in ast.walk(collect) if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute)
                 and n.func.attr == '_capture_process']
        self.assertEqual(len(calls), 1)
        self.assertIsInstance(calls[0].args[0], ast.Subscript)


class CompatibilityTests(ResolverCase):
    def function(self, raw, name):
        node = next(n for n in ast.parse(raw).body if isinstance(n, (ast.FunctionDef, ast.ClassDef)) and n.name == name)
        return ast.dump(node, include_attributes=False)

    def test_old_adapter_core_methods_unchanged(self):
        old = self.fixture.baseline['adapter_methods']
        new = ast.parse((POST / 'msrv_adapter.py').read_bytes())
        def methods(tree):
            klass = next(n for n in tree.body if isinstance(n, ast.ClassDef) and n.name == 'FixedAdapter')
            return {n.name: ast.dump(n, include_attributes=False) for n in klass.body if isinstance(n, ast.FunctionDef)}
        self.assertEqual(old, methods(new))

    def test_old_measure_core_unchanged(self):
        old, new = self.fixture.baseline['measure_functions'], (POST / 'controller/measure.py').read_bytes()
        for name in ('sample', 'target_state', 'initialize_target', 'run_measurement', 'parse_du', 'parse_df', 'remaining'):
            self.assertEqual(old[name], self.function(new, name))

    def test_sdk_exact10_not_expanded(self):
        spec = ast.parse((SOURCE / 'controller/frame_guard.py').read_bytes())
        old = next(ast.literal_eval(n.value) for n in spec.body if isinstance(n, ast.Assign)
                   and any(isinstance(t, ast.Name) and t.id == 'CONTROLLERS' for t in n.targets))
        self.assertEqual(len(old) + 1, 10)
        self.assertEqual(len(G.CONTROLLERS), 15)
        self.assertEqual(len(G.NEW_CONTROLLERS), 5)
        self.assertFalse((POST / 'controller/frame_guard.py').exists())

    def test_sdk_bootstrap_branch_and_raw_shape_preserved(self):
        text = (POST / 'msrv_adapter.py').read_text()
        self.assertIn('"bootstrap-before-generation"', text)
        self.assertIn('nonce_ready=generation is not None', text)
        self.assertIn('elif {r.get("kind") for r in accepted} != {"du", "df"}', text)
        self.assertIn('if resolver:\n        receipt["measurement_kind"]', text)

    def test_shared_private_wait_body_ast_equal(self):
        old = self.fixture.baseline['adapter_methods']
        new = ast.parse((POST / 'msrv_adapter.py').read_bytes())
        original = self.fixture.baseline['wait_ready_tail']
        extracted = next(n for n in new.body if isinstance(n, ast.FunctionDef) and n.name == '_wait_ready')
        self.assertEqual(original, [ast.dump(n) for n in extracted.body])

    def test_owned_lifecycle_and_limits_reused(self):
        text = (POST / 'controller/resolver_run.sh').read_text()
        for token in ('--kill-after=10s', 'wait "$stage_pid"', 'ack-owned', 'postflight-owned', 'stop-owned',
                      '12582912', '6291456', 'deadline --seconds 600', 'foreign_observation'):
            self.assertIn(token, text)
        self.assertNotIn('kill -TERM -- -', text)
        self.assertNotIn('pkill', text)
        stage = (POST / 'controller/resolver_stages.sh').read_text()
        self.assertIn('source "$frame/controller/anchor.sh"', stage)
        self.assertNotIn('exec python', stage)

    def test_no_legacy_sdk_call_or_fake_success(self):
        source = (POST / 'controller/resolver_guard.py').read_text()
        for token in ('msrv_capture.capture(', 'collect_owned(', 'acceptance.run(', 'GUARD_POLICY'):
            self.assertNotIn(token, source)
        policy = G.Scope.__dict__['resource_policy'].fget(types.SimpleNamespace())
        for key in ('plan_verified', 'raw_pending_verified', 'output_seal_verified', 'frozen_source_complete', 'frame_consumed'):
            self.assertNotIn(key, policy)

    def test_no_new_five_controller_timeout_engine(self):
        text = (POST / 'controller/resolver_guard.py').read_text()
        self.assertNotIn('signal.setitimer(', text)
        self.assertNotIn('start_new_session=True', text)
        self.assertNotIn('os.kill(', text)


class CollectionUnitDataTests(Files):
    """Execute collect's Python control flow with explicit unit-data process records."""
    def setUp(self):
        super().setUp()
        self.root, self.frame = self.path / 'repo', self.path / 'frame'
        self.root.mkdir()
        self.frame.mkdir()
        (self.frame / 'guard-checkpoints').mkdir()
        old = self.file('before.lock', lock(packages()))
        (self.root / 'Cargo.lock').write_bytes(old.read_bytes())
        self.scope = G.Scope.__new__(G.Scope)
        self.scope.plan = dict(old_before=G.descriptor(old), frame_id='unit-collection')
        self.scope.binding = dict(frame_id='unit-collection', run_id='d' * 32, controller_sha256='e' * 64)
        G.dump(self.frame / 'resolver-consumed.json', dict(run_id=self.scope.binding['run_id'],
                                                        unit_data_only=True))
        G.dump(self.frame / 'resolver-freeze.json', dict(unit_data_only=True))
        G.dump(self.frame / 'resolver-plan.json', dict(unit_data_only=True))
        self.scope.frame = self.frame
        self.scope.verify_sources_configs_plan = lambda: None
        self.calls = []
        self.exit_for_update = 0
        scope = self.scope
        class UnitAdapter:
            def __init__(self, passed):
                if passed is not scope:
                    raise AssertionError('unexpected scope')
            def checkpoint(self, phase, frame, binding):
                scope.verify_lock_for_current_role()
        self.adapter = types.SimpleNamespace(ResolverResourceAdapter=UnitAdapter)
        self.io = types.SimpleNamespace(_capture_process=lambda *args: self.fixture.bridge(self, *args))
        for item in (patch.object(G, 'ROOT', self.root), patch.object(G, 'FRAME', self.frame),
                     patch.object(G, 'Scope', return_value=scope),
                     patch.object(G, 'import_adapter', return_value=(self.adapter, self.io)),
                     patch.object(G, 'source_universe', return_value={}),
                     patch.object(G, 'registry_closure', return_value=[]),
                     patch.object(G, 'changed_registry_records', return_value=[])):
            item.start()
            self.addCleanup(item.stop)

    def unit_process_data(self, argv, env, cwd, destination, checkpoint):
        role = next(name for name, fixed in G.fixed_commands().items() if argv == fixed)
        self.calls.append(role)
        checkpoint('before-spawn')
        checkpoint('spawned')
        if role == 'update':
            (self.root / 'Cargo.lock').write_bytes(lock(packages(True)))
        if role.endswith('version'):
            raw = ('release: 1.99.1\nhost: ' + G.TRIPLE + '\n').encode()
        elif role.startswith('metadata-'):
            raw = b'{"version":1,"packages":[],"resolve":{}}'
        else:
            raw = b'UNIT DATA, NOT REAL CARGO OUTPUT'
        stdout = G.write(destination / 'stdout.raw', raw)
        stderr = G.write(destination / 'stderr.raw', b'')
        now = G.time.time_ns()
        value = dict(argv=argv, env=env, cwd=str(cwd), pid=999, pgid=os.getpgrp(),
                     exit_code=self.exit_for_update if role == 'update' else 0, completed=True,
                     started_ns=now, finished_ns=now, stdout=stdout, stderr=stderr)
        G.dump(destination / 'process.json', value)
        checkpoint('after-reap')
        return value

    def test_callable_collect_fixed_six_and_provisional_only(self):
        G.collect()
        self.assertEqual(self.calls, list(G.ROLES))
        value = G.load(self.frame / 'resolver-receipt.json')
        self.assertTrue(value['candidate_only'])
        self.assertFalse(value['semantic_contract_satisfied'])
        self.assertFalse(value['release_approved'])
        self.assertTrue((self.frame / 'lock-window-closed.json').is_file())
        self.assertEqual(G.read(self.frame / 'candidate.lock'), lock(packages(True)))

    def test_nonzero_update_stops_before_fetch(self):
        self.exit_for_update = 17
        with self.assertRaises(ValueError):
            G.collect()
        self.assertEqual(self.calls, list(G.ROLES[:3]))
        self.assertFalse((self.frame / 'resolver-receipt.json').exists())
        self.assertFalse((self.frame / 'updated-lock.json').exists())

    def test_exclusive_no_retry_same_frame(self):
        G.collect()
        with self.assertRaises(FileExistsError):
            G.collect()


class AdditionalBoundaryTests(Files):
    def test_unknown_operation_and_options_rejected_before_process(self):
        for case, argv in ((0, ['run-anything']), (1, ['verify', '--mode', 'online']),
                           (2, ['verify', '--timeout-pid', '123']), (3, ['verify', '--repo', '/tmp']),
                           (4, ['collect', '--output', '/tmp'])):
            with self.subTest(case=case), self.assertRaises((SystemExit, ValueError)):
                G.main(argv)

    def test_old_removed_record_may_be_yanked_but_not_adopted(self):
        raw = json.dumps(dict(name='removed', vers='1.0.0', cksum='a' * 64, yanked=True)).encode()
        value = G.official_record(raw, 'removed', '1.0.0', 'a' * 64, require_available=False)
        self.assertTrue(value['yanked'])
        with self.assertRaises(ValueError):
            G.official_record(raw, 'removed', '1.0.0', 'a' * 64)

    def test_freeze_extra_approval_rejected(self):
        with self.assertRaises(ValueError):
            G.validate_freeze(dict(approved=True))

    def test_review_extra_command_rejected(self):
        with self.assertRaises(ValueError):
            G.validate_review(dict(command=['anything']))

    def test_postimages_compile_without_bytecode_or_execution(self):
        for path in POST.rglob('*.py'):
            compile(path.read_bytes(), str(path), 'exec', dont_inherit=True)

    def test_byte_identical_capture(self):
        original = self.fixture.data / 'host-capture.data'
        self.assertEqual((BASE / 'raw/capture.py').read_bytes(), original.read_bytes())
        self.assertEqual(hashlib.sha256(original.read_bytes()).hexdigest(),
                         '6a0e0dd511bab48dfd8c849158b9f8499710ee70898679a2be4fd6916a37f53b')

    def test_host_limits_are_real_not_self_reported(self):
        import resource
        self.assertGreaterEqual(os.getpriority(os.PRIO_PROCESS, 0), 19)
        self.assertEqual(resource.getrlimit(resource.RLIMIT_CPU), (180, 180))
        self.assertEqual(resource.getrlimit(resource.RLIMIT_NOFILE), (256, 256))
        self.assertEqual(resource.getrlimit(resource.RLIMIT_FSIZE), (128 * 1024 ** 2, 128 * 1024 ** 2))


class NormalFixtureCompatibilityTests(Files):
    def setUp(self):
        super().setUp()
        self.controller = self.path / 'controller'
        self.controller.mkdir()
        self.pins = json.loads((POST / 'prefixedsupport/resources/normal-entry-v6/pins.json').read_bytes())
        for name in G.CONTROLLERS:
            candidate = POST / 'controller' / name
            source = candidate if candidate.exists() else SOURCE / 'controller' / name
            (self.controller / name).write_bytes(source.read_bytes())
        syntax = ast.parse((POST / 'prefixedsupport/normal_entry_fixtures.py').read_bytes())
        definitions = [node for node in syntax.body if isinstance(node, ast.FunctionDef)
                       and node.name in ('checksum', 'authenticated_bytes', 'require_controller_inventory')]
        context = dict(hashlib=hashlib)
        exec(compile(ast.Module(body=definitions, type_ignores=[]), 'pure_fixture_inventory', 'exec'), context)
        self.check = context['require_controller_inventory']

    def test_sdk_exact10_separate_resolver_exact5(self):
        self.check(self.controller, self.pins)
        self.assertEqual(set(self.pins['controllers']), set(G.OLD_CONTROLLERS))
        self.assertEqual(set(self.pins['resolver_controllers']), set(G.NEW_CONTROLLERS))
        self.assertTrue(set(self.pins['controllers']).isdisjoint(self.pins['resolver_controllers']))

    def test_unknown_source_controller_rejected(self):
        (self.controller / 'backdoor.sh').write_bytes(b'unit-data')
        with self.assertRaises(ValueError):
            self.check(self.controller, self.pins)

    def test_tampered_resolver_rejected(self):
        (self.controller / 'resolver_guard.py').write_bytes(b'unit-data')
        with self.assertRaises(ValueError):
            self.check(self.controller, self.pins)

    def test_old_fixture_bytes_and_graph_pins_unchanged(self):
        v5 = json.loads((SOURCE / 'prefixedsupport/resources/normal-entry-v5/pins.json').read_bytes())
        for key in ('data', 'graph', 'legacy'):
            self.assertEqual(self.pins[key], v5[key])
        for key in G.OLD_CONTROLLERS:
            expected = G.sha((POST / 'controller/measure.py').read_bytes()) if key == 'measure.py' else v5['controllers'][key]
            self.assertEqual(self.pins['controllers'][key], expected)
        self.assertFalse((POST / 'prefixedsupport/resources/normal-entry-v5').exists())

    def test_new_loader_pin_self_consistency(self):
        syntax = ast.parse((POST / 'prefixedsupport/normal_entry_fixtures.py').read_bytes())
        actual = next(ast.literal_eval(node.value) for node in syntax.body if isinstance(node, ast.Assign)
                      and any(isinstance(t, ast.Name) and t.id == 'PIN_SHA256' for t in node.targets))
        self.assertEqual(actual, G.sha((POST / 'prefixedsupport/resources/normal-entry-v6/pins.json').read_bytes()))



class OwnedHelperTests(Files):
    def setUp(self):
        super().setUp()
        self.frame = self.path / 'frame'
        self.controller = self.frame / 'controller'
        self.controller.mkdir(parents=True)
        self.helper = self.controller / 'owned_control.py'
        self.helper.write_bytes((SOURCE / 'controller/owned_control.py').read_bytes())
        bad = Path(importlib.util.cache_from_source(str(self.helper)))
        bad.parent.mkdir()
        bad.write_bytes(importlib.util.MAGIC_NUMBER + struct.pack('<I', 1) + b'X' * 8
                        + marshal.dumps(compile('raise AssertionError("OWNED BAD PYC")', str(self.helper), 'exec')))
        self.p = patch.object(G, 'FRAME', self.frame)
        self.p.start()
        self.addCleanup(self.p.stop)

    def test_F1_actual_owned_helper_raw_ignores_bad_cache(self):
        owned = G.owned_module()
        self.assertEqual(owned.HELPER_SECONDS, 1.0)
        self.assertEqual(owned.COMPLETION_SECONDS, 610.0)

    def test_F1_owned_helper_changed_rejected_before_exec(self):
        self.helper.write_bytes(b'raise AssertionError("UNAUTHENTICATED OWNED")\n')
        with self.assertRaises(ValueError):
            G.owned_module()

    def test_F2_old_helper_stop_targets_only_original_timeout(self):
        owned = G.owned_module()
        claim = dict(timeout=dict(pid=123, pgid=123))
        events = []
        with (patch.object(owned, 'snapshot', return_value=({123: claim['timeout']}, 'unit-ps')),
             patch.object(owned, 'authenticate', return_value=claim),
             patch.object(owned, 'identity', side_effect=lambda row: row),
             patch.object(owned, 'publish', side_effect=lambda *args: events.append(args[-1])),
             patch.object(owned.os, 'kill') as signal):
            self.assertEqual(owned.stop.__wrapped__(self.path), 0)
            signal.assert_called_once_with(123, owned.signal.SIGTERM)
        self.assertTrue(events[0]['signal_sent'])

    def test_F2_descendant_residual_is_pending_no_extra_kill(self):
        owned = G.owned_module()
        claim = dict(timeout=dict(pid=123, pgid=123))
        residual = dict(pid=124, pgid=123)
        events = []
        with (patch.object(owned, 'authenticate', return_value=claim),
             patch.object(owned, 'snapshot', return_value=({124: residual}, 'unit-ps')),
             patch.object(owned, 'publish', side_effect=lambda *args: events.append(args[-1])),
             patch.object(owned.os, 'kill') as signal):
            self.assertEqual(owned.postflight.__wrapped__(self.path), 1)
            signal.assert_not_called()
        self.assertEqual(events[0]['state'], 'pending')
        self.assertFalse(events[0]['additional_kill_performed'])


class ClockAlarm:
    SIGALRM = 14
    ITIMER_REAL = 0

    def __init__(self):
        self.now = 0.0
        self.deadline = None
        self.events = []
        self.handler = None

    def signal(self, number, handler):
        self.events.append(('handler', number))
        self.handler = handler

    def setitimer(self, number, seconds):
        self.events.append(('timer', number, seconds))
        if self.deadline is not None:
            raise AssertionError('budget reset/reopened/extended')
        self.deadline = self.now + seconds

    def advance(self, phase, seconds):
        if self.deadline is None:
            raise AssertionError('unbudgeted authentication/import/body')
        self.events.append((phase, self.now))
        self.now += seconds
        if self.now >= self.deadline:
            self.handler(self.SIGALRM, None)


class PublicationBudgetTests(ResolverCase):
    def run_flow(self, costs=None, failure=None, operation='publish-resource'):
        clock = ClockAlarm()
        costs = costs or {}
        scope = types.SimpleNamespace()

        def phase(name):
            clock.advance(name, costs.get(name, 0))
            if name == failure:
                raise ValueError('unit failure: ' + name)

        def authenticate():
            phase('auth')
            return scope

        def retained_import(value):
            self.assertIs(value, scope)
            phase('import')
            return adapter, None

        def publish(value):
            self.assertIs(value, scope)
            phase('body')
            phase('after-measurement')
            phase('audit-write')

        adapter = types.SimpleNamespace(resolver_publish_resource=publish)
        patches = [patch.object(G, 'alarm', clock), patch.object(G, 'Scope', side_effect=authenticate),
                   patch.object(G, 'import_adapter', side_effect=retained_import)]
        self.clock = clock
        with contextlib.ExitStack() as stack:
            for item in patches:
                stack.enter_context(item)
            G.main([operation])
        return clock

    def test_D1_budget_before_auth_import_body_audit(self):
        clock = self.run_flow()
        self.assertEqual([e[0] for e in clock.events],
                         ['handler', 'timer', 'auth', 'import', 'body', 'after-measurement', 'audit-write'])
        self.assertEqual(clock.events[1], ('timer', 0, 1))

    def test_D1_slow_full_auth_times_out_before_import(self):
        with self.assertRaises(TimeoutError):
            self.run_flow({'auth': 1.01})
        self.assertNotIn('import', [e[0] for e in self.clock.events])

    def test_D1_slow_retained_import_times_out_before_body(self):
        with self.assertRaises(TimeoutError):
            self.run_flow({'import': 1.01})
        self.assertNotIn('body', [e[0] for e in self.clock.events])

    def test_D1_slow_body_times_out(self):
        with self.assertRaises(TimeoutError):
            self.run_flow({'body': 1.01})

    def test_D1_after_measurement_uses_original_deadline(self):
        with self.assertRaises(TimeoutError):
            self.run_flow({'auth': .3, 'import': .3, 'body': .2, 'after-measurement': .21})

    def test_D1_slow_audit_write_times_out(self):
        with self.assertRaises(TimeoutError):
            self.run_flow({'auth': .2, 'import': .2, 'body': .2, 'audit-write': .41})

    def test_D1_cumulative_not_per_phase(self):
        with self.assertRaises(TimeoutError):
            self.run_flow({'auth': .4, 'import': .4, 'body': .21})

    def test_D1_exact_one_second_rejected(self):
        with self.assertRaises(TimeoutError):
            self.run_flow({'auth': 1})

    def test_D1_once_start_no_extension(self):
        clock = self.run_flow({'auth': .3, 'import': .3, 'body': .2, 'audit-write': .1})
        self.assertEqual(clock.deadline, 1)
        self.assertEqual(sum(e[0] == 'timer' for e in clock.events), 1)

    def test_D1_auth_failure_does_not_execute_import(self):
        with self.assertRaisesRegex(ValueError, 'auth'):
            self.run_flow(failure='auth')
        self.assertEqual([e[0] for e in self.clock.events], ['handler', 'timer', 'auth'])

    def test_D1_import_failure_does_not_publish(self):
        with self.assertRaisesRegex(ValueError, 'import'):
            self.run_flow(failure='import')
        self.assertNotIn('body', [e[0] for e in self.clock.events])

    def test_D1_audit_failure_not_success(self):
        with self.assertRaisesRegex(ValueError, 'audit-write'):
            self.run_flow(failure='audit-write')

    def test_D1_failure_write_does_not_reopen_budget(self):
        with self.assertRaises(ValueError):
            self.run_flow({'auth': .8}, failure='auth')
        tree = ast.parse((POST / 'controller/resolver_guard.py').read_bytes())
        entry = ast.Module(body=[tree.body[-1]], type_ignores=[])
        def failed_main():
            raise ValueError('failed preamble')
        def failed_write(*args, **kwargs):
            self.clock.advance('failure-write', .21)
        namespace = dict(G.__dict__, __name__='__main__', main=failed_main, print=failed_write)
        with self.assertRaises(TimeoutError):
            exec(compile(entry, '<candidate failure entry>', 'exec'), namespace)
        self.assertEqual(self.clock.deadline, 1)
        self.assertEqual(sum(e[0] == 'timer' for e in self.clock.events), 1)

    def test_D1_existing_mechanism_ast_identical(self):
        def function(path):
            return next(n for n in ast.parse(path.read_bytes()).body
                        if isinstance(n, ast.FunctionDef) and n.name == 'watcher_budget')
        current = function(SOURCE / 'controller/frame_guard.py')
        candidate = function(POST / 'controller/resolver_guard.py')
        for node in ast.walk(candidate):
            if isinstance(node, ast.Name) and node.id == 'alarm':
                node.id = 'signal'
        self.assertEqual(ast.dump(candidate), ast.dump(current))

    def test_D1_no_sdk_budget_import_or_second_call(self):
        tree = ast.parse((POST / 'controller/resolver_guard.py').read_bytes())
        calls = [n for n in ast.walk(tree) if isinstance(n, ast.Call)
                 and isinstance(n.func, ast.Name) and n.func.id == 'watcher_budget']
        self.assertEqual(len(calls), 1)
        self.assertNotIn('frame_guard as budget', (POST / 'controller/resolver_guard.py').read_text())

    def test_D1_stop_request_before_completion_and_publication(self):
        source = (POST / 'controller/resolver_run.sh').read_text()
        loop = source[source.index('  while kill -0 "$stage_pid"'):]
        self.assertLess(loop.index('resolver-capture-stop-request.json'), loop.index('owned-completion.json'))
        self.assertLess(loop.index('resolver-capture-stop-request.json'), loop.index('publish-resource'))
        self.assertIn('stop-owned --frame "$frame" --repo "$root"', loop)
        self.assertIn('gtimeout --kill-after=10s "${budget}s"', source)


class MeasurementBudgetTests(Files):
    def sample(self, du=0, df=0, audit=0, write_failure=False):
        now = [0.0]
        directory = self.path.joinpath(*self.fixture.baseline['measurement_relative'])
        directory.mkdir(parents=True)
        args = types.SimpleNamespace(deadline='600', output_dir=str(directory), sample_id='loop-1',
                                     initial=False, expected_identity='t', expected_registry_identity='r')
        self.ends = []
        def run(kind, argv, attempt, end, original, sample_id):
            self.ends.append((end, original))
            now[0] += du if kind == 'resolver-du' else df
            raw = ('10\t' + str(M.TARGET) + '\n20\t' + str(M.REGISTRY) + '\n').encode()
            return (100 if kind == 'df' else None), dict(exit_code=0, stdout_b64=base64.b64encode(raw).decode())
        def write(*args):
            now[0] += audit
            if write_failure:
                raise OSError('unit audit write failure')
        with (patch.object(M, 'ROOT', self.path),
              patch.object(M, 'time', types.SimpleNamespace(monotonic=lambda: now[0])),
              patch.object(M, 'resolver_root_state', return_value='owned'),
              patch.object(M, 'run_measurement', side_effect=run),
              patch.object(M, 'write_json_exclusive', side_effect=write),
              contextlib.redirect_stdout(io.StringIO())):
            return M.resolver_sample(args)

    def test_D1_du_df_same_original_single_ceiling(self):
        self.assertEqual(self.sample(du=.3, df=.3, audit=.05), 0)
        self.assertEqual(self.ends, [(1, 600), (1, 600)])

    def test_D1_measurement_audit_cannot_extend_after_du(self):
        self.assertNotEqual(self.sample(du=.9, audit=.11), 0)
        self.assertEqual(self.ends, [(1, 600)])

    def test_D1_measurement_after_df_audit_still_bounded(self):
        self.assertNotEqual(self.sample(du=.3, df=.3, audit=.11), 0)
        self.assertEqual(self.ends, [(1, 600), (1, 600)])

    def test_D1_measurement_failure_write_not_success(self):
        self.assertNotEqual(self.sample(write_failure=True), 0)


class ShellTests(Files):
    def setUp(self):
        super().setUp()
        self.p = patch.object(G, 'OUT', self.path)
        self.p.start()
        self.addCleanup(self.p.stop)
        for name in ('shell-postflight-finalized.txt', 'postflight-exit.txt', 'exit.txt', 'stage-exit.txt'):
            self.file(name, b'0\n')
        for name in ('remaining-stage-group.txt', 'remaining-rust-processes.txt'):
            self.file(name, b'')
        self.summary = dict.fromkeys(('gate_exit', 'snapshot_exit', 'snapshot_compare_exit', 'frame_compare_exit',
            'output_compare_exit', 'lock_after_hash_exit', 'final_sample_exit', 'rust_scan_exit',
            'group_scan_exit', 'acceptance_compare_exit', 'summary_exit'), '0')
        self.summary.update(scope_note='Only narrow cargo/rustc/rustdoc process-name and recorded stage-group observations; no global descendant absence claim',
            unrelated_rust_policy='Observed separately; only owned stage-group absence is a postflight requirement')
        self.save()

    def save(self):
        (self.path / 'postflight-summary.txt').write_text(''.join(k + '=' + v + '\n' for k, v in self.summary.items()))

    def assert_failed_receipt(self):
        with (patch.object(G, 'Scope', side_effect=AssertionError('must reject shell before scope')),
              patch.object(G, 'partial', return_value={'unit_data': True}), self.assertRaises(ValueError)):
            G.postflight()
        self.assertEqual(G.load(self.path / 'resolver-postflight.json')['state'], 'failed')

    def test_F4_finalized_full_summary_required(self):
        self.assertEqual(len(G.shell_postflight()), 7)

    def test_F4_ps_failure(self):
        self.summary['rust_scan_exit'] = '1'
        self.save()
        with self.assertRaises(ValueError):
            G.shell_postflight()
        self.assert_failed_receipt()

    def test_F4_group_scan_failure(self):
        self.summary['group_scan_exit'] = '1'
        self.save()
        with self.assertRaises(ValueError):
            G.shell_postflight()
        self.assert_failed_receipt()

    def test_F4_summary_save_failure(self):
        self.summary['summary_exit'] = '1'
        self.save()
        with self.assertRaises(ValueError):
            G.shell_postflight()
        self.assert_failed_receipt()

    def test_F4_summary_missing(self):
        (self.path / 'postflight-summary.txt').rename(self.path / 'saved-summary.txt')
        with self.assertRaises(FileNotFoundError):
            G.shell_postflight()
        self.assert_failed_receipt()

    def test_F4_postflight_result_missing(self):
        (self.path / 'postflight-exit.txt').rename(self.path / 'saved-exit.txt')
        with self.assertRaises(FileNotFoundError):
            G.shell_postflight()
        self.assert_failed_receipt()

    def test_F4_postflight_failed(self):
        (self.path / 'postflight-exit.txt').write_bytes(b'1\n')
        with self.assertRaises(ValueError):
            G.shell_postflight()

    def test_F4_cleanup_failed_never_resolved(self):
        self.file('shell-cleanup-failed.txt', b'4\n')
        with patch.object(G, 'partial', return_value={'unit_data': True}), self.assertRaises(ValueError):
            G.postflight()
        self.assertEqual(G.load(self.path / 'resolver-postflight.json')['state'], 'failed')

    def test_F4_summary_component_missing(self):
        del self.summary['final_sample_exit']
        self.save()
        with self.assertRaises(ValueError):
            G.shell_postflight()

    def test_F4_group_residual(self):
        (self.path / 'remaining-stage-group.txt').write_bytes(b'unit residual\n')
        with self.assertRaises(ValueError):
            G.shell_postflight()

    def test_F4_summary_duplicate_rejected(self):
        with (self.path / 'postflight-summary.txt').open('a') as stream:
            stream.write('gate_exit=0\n')
        with self.assertRaises(ValueError):
            G.shell_postflight()

    def test_F4_success_dispatch_only_final_cleanup_success_branch(self):
        source = (POST / 'controller/resolver_run.sh').read_text()
        cleanup = source[source.index('cleanup_exit() {'):source.index("trap 'cleanup_exit")]
        self.assertIn('  else\n    # 成功receipt', cleanup)
        self.assertEqual(cleanup.count('"$guard" postflight || exiting=4'), 2)
        self.assertNotIn('"$guard" postflight || exit 4', source)
        self.assertLess(cleanup.index('[[ $interrupted -eq 0 ]] || exiting=130'),
                        cleanup.index('shell-cleanup-failed.txt'))


class RawClosureTests(Files):
    def setUp(self):
        super().setUp()
        self.root = self.path / 'repo'
        self.engine = self.root / 'scripts/testing/git_object_sdk'
        self.engine.mkdir(parents=True)
        self.file('repo/scripts/__init__.py', b'state = "source-scripts"\n')
        self.file('repo/scripts/testing/__init__.py', b'state = "source-testing"\n')
        self.file('repo/scripts/testing/git_object_sdk/__init__.py', b'state = "source-sdk"\n')
        self.file('repo/scripts/testing/git_object_sdk/msrv_adapter.py', b'state = "source-adapter"\n')
        self.file('repo/scripts/testing/git_object_sdk/owned_helper.py', b'state = "source-owned"\n')
        self.file('repo/scripts/testing/git_object_sdk/prefixedsupport/normal_entry_fixtures.py',
                  (POST / 'prefixedsupport/normal_entry_fixtures.py').read_bytes())
        paths = list(self.engine.rglob('*.py')) + [self.root / 'scripts/__init__.py', self.root / 'scripts/testing/__init__.py']
        hashes = {str(p): G.sha(p.read_bytes()) for p in paths}
        self.scope = types.SimpleNamespace(review={'implementation_files': hashes}, freeze_value={'source_files': hashes.copy()})
        self.saved = {n: m for n, m in sys.modules.items() if n == 'scripts' or n.startswith('scripts.')}
        for n in self.saved:
            del sys.modules[n]
        self.finders = list(sys.meta_path)
        self.addCleanup(self.restore)
        for p in (patch.object(G, 'ROOT', self.root), patch.object(G, 'ENGINE', self.engine),
                  patch.object(G, '_retained_imports', None)):
            p.start()
            self.addCleanup(p.stop)

    def restore(self):
        sys.meta_path[:] = self.finders
        for n in list(sys.modules):
            if n == 'scripts' or n.startswith('scripts.'):
                del sys.modules[n]
        sys.modules.update(self.saved)

    def cache(self, path, unchecked=False):
        code = compile('raise AssertionError("BAD CACHE EXECUTED")', str(path), 'exec')
        info = path.stat()
        header = importlib.util.MAGIC_NUMBER + (struct.pack('<I', 1) + b'X' * 8 if unchecked else
                                              struct.pack('<III', 0, int(info.st_mtime), info.st_size))
        cache = Path(importlib.util.cache_from_source(str(path)))
        cache.parent.mkdir(exist_ok=True)
        cache.write_bytes(header + marshal.dumps(code))

    def check_cache(self, relative, unchecked):
        self.cache(self.root / relative, unchecked)
        G.install_retained_imports(self.scope)
        adapter = importlib.import_module('scripts.testing.git_object_sdk.msrv_adapter')
        helper = importlib.import_module('scripts.testing.git_object_sdk.owned_helper')
        self.assertEqual(adapter.state, 'source-adapter')
        self.assertEqual(helper.state, 'source-owned')
        self.assertEqual(sys.modules['scripts'].state, 'source-scripts')
        self.assertEqual(sys.modules['scripts.testing'].state, 'source-testing')
        self.assertEqual(sys.modules['scripts.testing.git_object_sdk'].state, 'source-sdk')

    def test_F1_timestamp_badpyc(self):
        self.check_cache('scripts/testing/git_object_sdk/msrv_adapter.py', False)

    def test_F1_uncheckedhash_badpyc(self):
        self.check_cache('scripts/testing/git_object_sdk/msrv_adapter.py', True)

    def test_F1_cache_initializer(self):
        self.check_cache('scripts/__init__.py', True)

    def test_F1_sdk_initializer(self):
        self.check_cache('scripts/testing/git_object_sdk/__init__.py', False)

    def test_F1_owned_helper_cache(self):
        self.check_cache('scripts/testing/git_object_sdk/owned_helper.py', True)

    def test_F1_all_authenticated_before_initializer(self):
        (self.engine / 'owned_helper.py').write_bytes(b'raise AssertionError("UNAUTHENTICATED")\n')
        with self.assertRaises(ValueError):
            G.install_retained_imports(self.scope)
        self.assertNotIn('scripts', sys.modules)

    def test_F1_retained_raw_not_second_path_import(self):
        G.install_retained_imports(self.scope)
        (self.engine / 'owned_helper.py').write_bytes(b'raise AssertionError("SECOND READ")\n')
        self.assertEqual(importlib.import_module('scripts.testing.git_object_sdk.owned_helper').state, 'source-owned')

    def test_F1_preloaded_module_rejected(self):
        sys.modules['scripts'] = types.ModuleType('scripts')
        with self.assertRaises(ValueError):
            G.install_retained_imports(self.scope)

    def test_F1_unreviewed_initializer_rejected(self):
        del self.scope.review['implementation_files'][str(self.root / 'scripts/__init__.py')]
        with self.assertRaises(ValueError):
            G.install_retained_imports(self.scope)

    def test_F1_real_adapter_relative_io_closure_uses_retained_raw(self):
        for name in ('msrv_adapter.py', 'msrv_files.py', 'msrv_capture_io.py'):
            path = self.engine / name
            source = POST / name if (POST / name).is_file() else SOURCE / name
            path.write_bytes(source.read_bytes())
            digest = G.sha(path.read_bytes())
            self.scope.review['implementation_files'][str(path)] = digest
            self.scope.freeze_value['source_files'][str(path)] = digest
        self.cache(self.engine / 'msrv_files.py', True)
        self.cache(self.engine / 'msrv_capture_io.py', False)
        self.scope.verify_sources_configs_plan = lambda: None
        adapter, io = G.import_adapter(self.scope)
        self.assertTrue(hasattr(adapter, 'ResolverResourceAdapter'))
        self.assertTrue(callable(io._capture_process))
        self.assertEqual(sys.modules['scripts.testing.git_object_sdk.msrv_files'].__file__, str(self.engine / 'msrv_files.py'))
