"""HOST unit data only. No E2E, ownership, Cargo, registry, or provenance claim."""

import copy
import json
import unittest
from unittest.mock import patch

from .prefixedsupport.resolver_case_inputs import prepare, lock


G = M = F = A = IO = POST = SOURCE = BASE = None


class ResolverCase(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        global G, M, F, A, IO, POST, SOURCE, BASE
        G, M, F, A, IO, POST, SOURCE, BASE = prepare(cls, __file__)

    def setUp(self):
        self.fixture.configure_case(self)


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
