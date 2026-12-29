"""HOST unit data only. No E2E, ownership, Cargo, registry, or provenance claim."""

import ast
import contextlib
import json
import types
import unittest
from unittest.mock import patch

from .prefixedsupport.resolver_case_inputs import prepare, ClockAlarm


G = M = F = A = IO = POST = SOURCE = BASE = None


class ResolverCase(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        global G, M, F, A, IO, POST, SOURCE, BASE
        G, M, F, A, IO, POST, SOURCE, BASE = prepare(cls, __file__)

    def setUp(self):
        self.fixture.configure_case(self)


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
        current = function(self.fixture.controllers / 'frame_guard.py')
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
