"""Five review regressions using actual finite filesystem fixtures and callbacks."""

from dataclasses import replace
import sys
from types import CodeType
import unittest

from test_runner_platform_native_reporter import Fixture, sample
from runner_platform.native_reporter_values import DEFAULT_LIMITS
from runner_platform.native_reporter_test_support import replace_suite_dispatch


class NativeReporterV2Tests(unittest.TestCase):
    def fixture(self, source=None, sources=None):
        fixture = Fixture(sources or {"test_sample": source})
        self.addCleanup(fixture.close)
        return fixture

    def refused(self, observation):
        self.assertFalse(observation["events_complete"])
        self.assertTrue(observation["producer_errors"])
        self.assertFalse(any(item["kind"] == "end" for item in observation["events"]))
        self.assertEqual(observation["export_status"], "non_exportable")
        self.assertTrue(observation["restored_identity"])
        self.assertIsNone(sys.getprofile())

    def test_suite_instance_dispatch_refuses_bodyless_success(self):
        source = sample("  marker.append('actual body')\n", before="marker = []\n",
            after="def forged(result):\n marker.append('forged dispatch')\n result.startTest(case)\n result.addSuccess(case)\n result.stopTest(case)\n")
        for name in ("run", "_handleClassSetUp", "_handleModuleFixture", "_removeTestAtIndex", "__iter__"):
            with self.subTest(dispatch=name):
                fixture = self.fixture(source)
                module = fixture.loaded[0].module
                module.case = fixture.cases[0]
                inner = unittest.TestSuite(fixture.cases)
                replace_suite_dispatch(inner, name, module.forged)
                suite = unittest.TestSuite([inner]) if name != "run" else inner
                observed = fixture.observe(suite=suite)
                self.refused(observed)
                self.assertEqual(module.marker, [])
                self.assertEqual(observed["counts"]["testsRun"], 0)
                self.assertEqual(observed["callback_counts"], {})
                self.assertEqual(observed["events"], ())

    def test_same_line_nested_lambda_cannot_replace_direct_method(self):
        fixture = self.fixture("import unittest\nmarker = []\nclass Sample(unittest.TestCase):\n def test_one(self): return (lambda self: marker.append('nested body'))(self)\n")
        binding = fixture.bindings[0]
        original = binding.code
        nested = next(item for item in original.co_consts if type(item) is CodeType)
        self.assertEqual(nested.co_firstlineno, original.co_firstlineno)
        binding.function.__code__ = nested
        fixture.bindings = [replace(binding, code=nested)]
        try:
            observed = fixture.observe()
        finally:
            binding.function.__code__ = original
        self.refused(observed)
        self.assertEqual(fixture.loaded[0].module.marker, [])
        self.assertEqual(observed["counts"]["testsRun"], 0)
        self.assertEqual(observed["events"], ())

    def test_super_retention_overflow_keeps_real_counts_once_and_prefix(self):
        methods = []
        bodies = {"failure": "self.fail('failure')", "error": "raise RuntimeError('error')",
                  "skip": "self.skipTest('skip')", "expected": "self.fail('expected')", "unexpected": "pass"}
        for kind, body in bodies.items():
            for index in range(4):
                decorator = " @unittest.expectedFailure\n" if kind in ("expected", "unexpected") else ""
                methods.append(decorator + f" def test_{kind}_{index}(self):\n  retain(self._outcome.result)\n  marker.append('{kind}')\n  {body}\n")
        for kind, body in (("failure", "self.fail('sub failure')"), ("error", "raise RuntimeError('sub error')"),
                           ("skip", "self.skipTest('sub skip')")):
            methods.append(f" def test_sub_{kind}(self):\n  retain(self._outcome.result)\n  marker.append('sub {kind}')\n  for value in range(4):\n   with self.subTest(value=value): {body}\n")
        fixture = self.fixture("import unittest\nmarker = []\nretained = []\ndef retain(result):\n if not retained: retained.append(result)\nclass Sample(unittest.TestCase):\n" + "".join(methods))
        observed = fixture.observe(limits=dict(DEFAULT_LIMITS, events=3))
        result = fixture.loaded[0].module.retained[0]
        self.assertLessEqual(sum(len(getattr(result, name)) for name in (
            "failures", "errors", "skipped", "expectedFailures", "unexpectedSuccesses", "collectedDurations")), 3)
        self.refused(observed)
        self.assertTrue(observed["counts_complete"])
        self.assertEqual(observed["counts"], dict(testsRun=23, failures=8, errors=8, skipped=8,
                                                 expectedFailures=4, unexpectedSuccesses=4))
        self.assertEqual(len(fixture.loaded[0].module.marker), 23)
        callbacks = {key: value for key, value in observed["callback_counts"].items() if key != "suite_exit"}
        self.assertEqual(observed["super_callback_counts"], callbacks)
        self.assertEqual(observed["super_completed_counts"], callbacks)
        self.assertEqual(callbacks["addSubTest"], 8)
        self.assertEqual(callbacks["addSkip"], 8)
        self.assertFalse(observed["result_retention_complete"])
        usage = observed["result_retention_usage"]
        self.assertEqual(usage["records"], 3)
        self.assertLessEqual(usage["bytes"], observed["limits"]["raw_bytes"])
        self.assertLessEqual(usage["nodes"], observed["limits"]["json_nodes"])
        self.assertEqual(sum(row["retained"] for row in observed["result_counts"].values()), 3)
        self.assertTrue(all(row["intact"] for row in observed["result_counts"].values()))
        self.assertEqual(observed["result_counts"]["collectedDurations"]["attempted"], 23)
        self.assertEqual([item["kind"] for item in observed["events"]], ["start", "outcome", "stop"])
        self.assertEqual([item["channel"] for item in observed["result_retained_prefix"]],
                         ["errors", "collectedDurations", "errors"])
        for channel in ("failures", "errors", "skipped", "expectedFailures", "unexpectedSuccesses"):
            self.assertEqual(observed["result_counts"][channel]["attempted"], observed["counts"][channel])
        self.assertFalse(result.wasSuccessful())
        late = self.fixture("import unittest\nretained = []\nclass Sample(unittest.TestCase):\n"
            " def test_a(self): retained.append(self._outcome.result)\n def test_b(self): pass\n"
            " def test_z(self): raise RuntimeError('late error')\n")
        late_observed = late.observe(limits=dict(DEFAULT_LIMITS, events=2))
        self.refused(late_observed)
        late_result = late.loaded[0].module.retained[0]
        self.assertEqual(len(late_result.errors), 0)
        self.assertEqual(late_observed["counts"]["errors"], 1)
        self.assertEqual(late_observed["result_counts"]["collectedDurations"]["retained"], 2)
        self.assertFalse(late_result.wasSuccessful())
        huge_skip = self.fixture(sample("  self.skipTest('x' * 1025)\n"))
        skip_observed = huge_skip.observe(limits=dict(DEFAULT_LIMITS, text_bytes=1024))
        self.refused(skip_observed)
        self.assertTrue(skip_observed["counts_complete"])
        self.assertEqual(skip_observed["counts"]["skipped"], 1)
        self.assertEqual(skip_observed["result_counts"]["skipped"]["retained"], 0)
        self.assertFalse(skip_observed["result_retention_complete"])
        for limits in (dict(DEFAULT_LIMITS, raw_bytes=128), dict(DEFAULT_LIMITS, json_nodes=8)):
            bounded = self.fixture(sample("  raise RuntimeError('bounded')\n")).observe(limits=limits)
            self.refused(bounded)
            self.assertEqual(bounded["counts"]["errors"], 1)
            self.assertEqual(bounded["result_retention_usage"]["records"], 0)
            self.assertLessEqual(bounded["result_retention_usage"]["bytes"], limits["raw_bytes"])
            self.assertLessEqual(bounded["result_retention_usage"]["nodes"], limits["json_nodes"])

    def test_exact_exception_allowlist_never_invokes_metaclass_equality(self):
        support = ("hooks = []\nclass Trap(type):\n def __eq__(cls, other):\n  hooks.append('eq')\n  raise RuntimeError('metaclass equality must not run')\n"
                   "class Foreign(Exception, metaclass=Trap):\n def __str__(self):\n  hooks.append('str')\n  raise RuntimeError('str must not run')\n")
        source = sample("  raise Foreign('not approved')\n")
        fixture = self.fixture(sources={"fixture_exception_support": support, "test_sample": source})
        fixture.bindings[0].module.Foreign = fixture.loaded[0].module.Foreign
        observed = fixture.observe()
        self.assertEqual(fixture.loaded[0].module.hooks, [])
        self.refused(observed)
        self.assertTrue(observed["counts_complete"])
        self.assertEqual(observed["counts"]["errors"], 1)
        self.assertEqual(observed["super_completed_counts"]["addError"], 1)

    def test_postflight_cycle_nan_and_unit_refreeze_keep_observation(self):
        mutations = (("policy_data['cycle'] = policy_data", "input_rehash_failed"),
                     ("policy_data['nan'] = float('nan')", "input_rehash_failed"),
                     ("unit_data['source_ids'].append(unit_data['source_ids'])", "unit_refreeze_failed"))
        for mutation, expected in mutations:
            with self.subTest(mutation=expected, expression=mutation):
                fixture = self.fixture(sample("  " + mutation + "\n"))
                fixture.loaded[0].module.policy_data = fixture.policy
                fixture.loaded[0].module.unit_data = fixture.unit
                observed = fixture.observe()
                self.refused(observed)
                self.assertIn(expected, observed["producer_errors"])
                self.assertFalse(observed["postflight_complete"])
                if expected == "input_rehash_failed":
                    self.assertIsNone(observed["input_digests_after"])
                self.assertTrue(observed["input_digests"]["policy"])
                self.assertTrue(observed["counts_complete"])
                self.assertEqual(observed["counts"]["testsRun"], 1)
                self.assertEqual([item["kind"] for item in observed["events"]], ["start", "outcome", "stop"])
                self.assertTrue(observed["owned_before_restore"])
                self.assertIsNone(observed["restore_error"])
                self.assertEqual(observed["source_before"], observed["source_after"])
                self.assertEqual(observed["unit"]["source_ids"], (fixture.bindings[0].source_id,))
