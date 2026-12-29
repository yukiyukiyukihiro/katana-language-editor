"""HOST unit data only. No E2E, ownership, Cargo, registry, or provenance claim."""

import ast
import hashlib
import json
import os
import types
import unittest

from .prefixedsupport.resolver_case_inputs import prepare, scratch, create_file


G = M = F = A = IO = POST = SOURCE = BASE = None


class ResolverCase(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        global G, M, F, A, IO, POST, SOURCE, BASE
        G, M, F, A, IO, POST, SOURCE, BASE = prepare(cls, __file__)

    def setUp(self):
        self.fixture.configure_case(self)


class Files(ResolverCase):
    def setUp(self):
        super().setUp()
        self.path = scratch(self, BASE)

    file = create_file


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
        spec = ast.parse((self.fixture.controllers / 'frame_guard.py').read_bytes())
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


class NormalFixtureCompatibilityTests(Files):
    def setUp(self):
        super().setUp()
        self.controller = self.path / 'controller'
        self.controller.mkdir()
        self.pins = json.loads((POST / 'prefixedsupport/resources/normal-entry-v6/pins.json').read_bytes())
        for name in G.CONTROLLERS:
            candidate = POST / 'controller' / name
            installed = self.fixture.controllers / name
            source = installed if installed.exists() else SOURCE / 'controller' / name
            if candidate.exists():
                source = candidate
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
