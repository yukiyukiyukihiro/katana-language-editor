"""D1 one-shot expiry HOST units; no real timer, signal, watcher or hard exit."""
import ast
import types
import unittest
from unittest.mock import patch

from pathlib import Path

POST = Path(__file__).resolve().parent


class HardExit(BaseException):
    pass


class OneShotAlarm:
    SIGALRM = 14
    ITIMER_REAL = 0

    def __init__(self):
        self.now = 0.0
        self.deadline = None
        self.started = False
        self.consumed = False
        self.fired = 0
        self.handler = None
        self.events = []

    def signal(self, number, handler):
        if self.started or number != self.SIGALRM:
            raise AssertionError('handler reset or unexpected signal')
        self.handler = handler
        self.events.append(('handler', number))

    def setitimer(self, number, seconds):
        if self.started or number != self.ITIMER_REAL or seconds != 1:
            raise AssertionError('reset/cancel/extension or changed ceiling')
        self.started = True
        self.deadline = self.now + seconds
        self.events.append(('timer', number, seconds))

    def advance(self, phase, seconds):
        if not self.started:
            raise AssertionError('unbudgeted phase')
        self.events.append((phase, self.now))
        self.now += seconds
        if self.deadline is not None and self.now >= self.deadline:
            # 単発alarmは例外送出より前に消費し、次のadvanceで再発火させない。
            self.deadline = None
            self.consumed = True
            self.fired += 1
            self.handler(self.SIGALRM, None)


class ExpiryBoundaryTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        from git_object_sdk.prefixedsupport.resolver_normal_fixtures import ResolverFixture

        cls.fixture = ResolverFixture(__file__)
        cls.addClassCleanup(cls.fixture.close)

    def flow(self, costs=None, failure=None, error_cost=0, legacy_v3=False, slow_format=False):
        G = self.fixture.guard
        basis = Path(G.__file__).parents[1]
        clock = OneShotAlarm()
        costs = costs or {}
        result = types.SimpleNamespace(clock=clock, output=[], exits=[], kind='return', code=None)
        scope = object()

        class SlowFailure(ValueError):
            def __str__(self):
                clock.advance('failure-format', error_cost)
                return 'unit slow failure'

        def phase(name):
            clock.advance(name, costs.get(name, 0))
            if name == failure:
                raise SlowFailure() if slow_format else ValueError('unit ' + name)

        def authenticate():
            phase('auth')
            return scope

        def retained_import(value):
            self.assertIs(value, scope)
            phase('import')
            return types.SimpleNamespace(resolver_publish_resource=publish), None

        def publish(value):
            self.assertIs(value, scope)
            for name in ('body', 'after-measurement', 'audit-write'):
                phase(name)

        def failed_write(*args, **kwargs):
            if clock.consumed:
                raise AssertionError('error output after consumed one-shot alarm')
            result.output.append((args, kwargs))
            clock.advance('failure-write', error_cost)

        def hard_exit(code):
            self.assertIs(type(code), int)
            result.exits.append(code)
            clock.events.append(('hard-exit', code))
            raise HardExit(code)

        tree = ast.parse((basis / 'controller/resolver_guard.py').read_bytes())
        entry = ast.Module(body=[tree.body[-1]], type_ignores=[])
        if legacy_v3:
            command = entry.body[0]
            outer = command.body[0]
            inner = outer.body[0]
            inner.handlers = [handler for handler in inner.handlers
                              if ast.dump(handler.type) != ast.dump(ast.Name(id='TimeoutError', ctx=ast.Load()))]
            command.body = [inner]
        namespace = dict(G.__dict__, __name__='__main__', main=lambda: G.main(['publish-resource']),
                         print=failed_write, os=types.SimpleNamespace(_exit=hard_exit))
        self.result = result
        with (patch.object(G, 'alarm', clock), patch.object(G, 'Scope', side_effect=authenticate),
              patch.object(G, 'import_adapter', side_effect=retained_import)):
            try:
                exec(compile(entry, '<candidate entry unit>', 'exec'), namespace)
            except HardExit as error:
                result.kind, result.code = 'hard-exit', error.args[0]
            except SystemExit as error:
                result.kind, result.code = 'system-exit', error.code
        return result

    def expired(self, result, output_count=0):
        self.assertEqual((result.kind, result.code, result.exits), ('hard-exit', 1, [1]))
        self.assertEqual(len(result.output), output_count)
        self.assertTrue(result.clock.consumed)
        self.assertIsNone(result.clock.deadline)
        self.assertEqual(result.clock.fired, 1)
        self.assertEqual(sum(event[0] == 'timer' for event in result.clock.events), 1)
        self.assertEqual(result.clock.events[-1], ('hard-exit', 1))

    def test_D1_expiry_during_auth_skips_failure_output(self):
        self.expired(self.flow({'auth': 1.01}))

    def test_D1_expiry_during_retained_import_skips_failure_output(self):
        self.expired(self.flow({'import': 1.01}))

    def test_D1_expiry_during_body_skips_failure_output(self):
        self.expired(self.flow({'body': 1.01}))

    def test_D1_expiry_after_measurement_skips_failure_output(self):
        self.expired(self.flow({'after-measurement': 1.01}))

    def test_D1_expiry_during_audit_skips_failure_output(self):
        self.expired(self.flow({'audit-write': 1.01}))

    def test_D1_expiry_cumulative_auth_import_body(self):
        self.expired(self.flow({'auth': .4, 'import': .4, 'body': .21}))

    def test_D1_exact_deadline_has_no_error_output(self):
        self.expired(self.flow({'auth': 1}))

    def test_D1_auth_failure_output_expires_at_original_deadline(self):
        self.expired(self.flow({'auth': .8}, failure='auth', error_cost=.21), output_count=1)

    def test_D1_import_failure_output_expires_at_original_deadline(self):
        self.expired(self.flow({'auth': .3, 'import': .5}, failure='import', error_cost=.21), output_count=1)

    def test_D1_audit_failure_output_expires_at_original_deadline(self):
        self.expired(self.flow({'audit-write': .8}, failure='audit-write', error_cost=.21), output_count=1)

    def test_D1_failure_format_expiry_has_no_output(self):
        self.expired(self.flow({'auth': .8}, failure='auth', error_cost=.21, slow_format=True))

    def test_D1_predeadline_failure_keeps_nonzero_diagnostic(self):
        result = self.flow({'auth': .2}, failure='auth', error_cost=.1)
        self.assertEqual((result.kind, result.code, result.exits), ('system-exit', 1, []))
        self.assertEqual(len(result.output), 1)
        self.assertFalse(result.clock.consumed)
        self.assertEqual(result.clock.deadline, 1)

    def test_D1_success_does_not_hard_exit_or_write(self):
        result = self.flow({'auth': .2, 'import': .2, 'body': .2, 'audit-write': .1})
        self.assertEqual((result.kind, result.exits, result.output), ('return', [], []))
        self.assertEqual(result.clock.deadline, 1)

    def test_D1_stub_consumes_before_exception_and_never_refires(self):
        clock = OneShotAlarm()
        def expire(*args):
            self.assertTrue(clock.consumed)
            self.assertIsNone(clock.deadline)
            raise TimeoutError('unit consumed')
        clock.signal(clock.SIGALRM, expire)
        clock.setitimer(clock.ITIMER_REAL, 1)
        with self.assertRaises(TimeoutError):
            clock.advance('auth', 1)
        clock.advance('after-consumption', 100)
        self.assertEqual(clock.fired, 1)

    def test_D1_stub_rejects_rearm_after_consumption(self):
        clock = OneShotAlarm()
        clock.signal(clock.SIGALRM, lambda *args: None)
        clock.setitimer(clock.ITIMER_REAL, 1)
        clock.advance('auth', 1)
        with self.assertRaises(AssertionError):
            clock.setitimer(clock.ITIMER_REAL, 1)

    def test_D1_outer_timeout_handler_is_only_immediate_nonzero_exit(self):
        entry = ast.parse((POST / 'controller/resolver_guard.py').read_bytes()).body[-1]
        outer = entry.body[0]
        self.assertIsInstance(outer, ast.Try)
        self.assertFalse(outer.finalbody)
        self.assertEqual(len(outer.handlers), 1)
        handler = outer.handlers[0]
        self.assertEqual(ast.dump(handler.type), ast.dump(ast.Name(id='TimeoutError', ctx=ast.Load())))
        self.assertEqual(len(handler.body), 1)
        expected = ast.parse('os._exit(1)').body[0]
        self.assertEqual(ast.dump(handler.body[0]), ast.dump(expected))
        inner = outer.body[0]
        self.assertIsInstance(inner, ast.Try)
        self.assertEqual(inner.handlers[0].type.id, 'TimeoutError')
        self.assertIsInstance(inner.handlers[0].body[0], ast.Raise)

    def test_D1_negative_v3_exhausted_alarm_attempts_failure_output(self):
        with self.assertRaisesRegex(AssertionError, 'output after consumed'):
            self.flow({'auth': 1.01}, legacy_v3=True)
        self.assertEqual(self.result.clock.fired, 1)
        self.assertEqual(self.result.exits, [])

    def test_D1_negative_v3_error_output_expiry_escapes_boundary(self):
        with self.assertRaises(TimeoutError):
            self.flow({'auth': .8}, failure='auth', error_cost=.21, legacy_v3=True)
        self.assertEqual(self.result.clock.fired, 1)
        self.assertEqual(self.result.exits, [])
