"""Three HighP2 regressions using finite real tempFS sources, not checkout bodies."""

import sys
import unittest

from test_runner_platform_native_reporter import Fixture, sample
from runner_platform.native_reporter_values import DEFAULT_LIMITS, Snapshot, json_cost


class NativeReporterV3Tests(unittest.TestCase):
    def fixture(self, source=None, sources=None):
        fixture = Fixture(sources or {"test_sample": source})
        self.addCleanup(fixture.close)
        return fixture

    def refused(self, observed):
        self.assertFalse(observed["events_complete"])
        self.assertEqual(observed["export_status"], "non_exportable")
        self.assertFalse(any(event["kind"] == "end" for event in observed["events"]))
        self.assertTrue(observed["restored_identity"])
        self.assertTrue(observed["owned_before_restore"])
        self.assertIsNone(observed["restore_error"])
        self.assertIsNone(sys.getprofile())

    def test_all_six_result_buffer_replacements_refuse_finished(self):
        channels = ("failures", "errors", "skipped", "expectedFailures", "unexpectedSuccesses", "collectedDurations")
        for channel in channels:
            with self.subTest(channel=channel):
                fixture = self.fixture(sample(
                    f"  result = self._outcome.result\n  retained.append(result)\n  result.{channel} = []\n",
                    before="retained = []\n"))
                observed = fixture.observe()
                result = fixture.loaded[0].module.retained[0]
                self.refused(observed)
                self.assertFalse(observed["counts_complete"])
                self.assertFalse(observed["result_retention_complete"])
                self.assertIn("result_counts_unavailable", observed["producer_errors"])
                self.assertEqual(observed["counts"]["testsRun"], 1)
                if channel != "collectedDurations":
                    self.assertIsNone(observed["counts"][channel])
                self.assertFalse(observed["result_counts"][channel]["intact"])
                self.assertTrue(all(observed["result_counts"][name]["intact"] for name in channels if name != channel))
                self.assertEqual([event["kind"] for event in observed["events"]], ["start", "outcome", "stop"])
                self.assertEqual(observed["callback_counts"]["addDuration"], 1)
                self.assertEqual(observed["super_completed_counts"]["addDuration"], 1)
                self.assertFalse(result.wasSuccessful())

    def test_snapshot_and_json_cost_unknown_metaclass_never_call_hooks(self):
        support = ("hooks = []\nclass Trap(type):\n"
            " def __eq__(cls, other):\n  hooks.append('eq')\n  raise RuntimeError('eq must not run')\n"
            " def __hash__(cls):\n  hooks.append('hash')\n  raise RuntimeError('hash must not run')\n"
            "class Foreign(metaclass=Trap):\n"
            " def __len__(self):\n  hooks.append('len')\n  raise RuntimeError('len must not run')\n"
            " def __iter__(self):\n  hooks.append('iter')\n  raise RuntimeError('iter must not run')\n"
            " def __str__(self):\n  hooks.append('str')\n  raise RuntimeError('str must not run')\n"
            " def __repr__(self):\n  hooks.append('repr')\n  raise RuntimeError('repr must not run')\n")
        fixture = self.fixture(sources={"fixture_value_support": support,
            "test_sample": sample("  with self.subTest(value=Foreign()):\n   pass\n")})
        module = fixture.loaded[0].module
        fixture.bindings[0].module.Foreign = module.Foreign
        observed = fixture.observe()
        self.refused(observed)
        self.assertTrue(observed["counts_complete"])
        self.assertEqual(observed["counts"]["testsRun"], 1)
        self.assertIn("callback_binding_or_detail", observed["producer_errors"])
        self.assertEqual(module.hooks, [])
        for convert, expected in ((lambda value: Snapshot(DEFAULT_LIMITS).value(value), "unsupported_exact_type"),
                                  (lambda value: json_cost(value, DEFAULT_LIMITS), "impure_event")):
            with self.assertRaisesRegex(ValueError, "^" + expected + "$"):
                convert(module.Foreign())
            self.assertEqual(module.hooks, [])

    def test_stdlib_postflight_exception_keeps_prefix_counts_and_profile(self):
        fixture = self.fixture(sources={"fixture_stdlib_support":
            "import unittest\ndef remove_wrapped():\n del unittest.TestCase.subTest.__wrapped__\n",
            "test_sample": sample("  remove_wrapped()\n")})
        fixture.bindings[0].module.remove_wrapped = fixture.loaded[0].module.remove_wrapped
        wrapper = unittest.TestCase.subTest
        original = wrapper.__wrapped__
        try:
            observed = fixture.observe()
        finally:
            wrapper.__wrapped__ = original
        self.refused(observed)
        self.assertFalse(observed["postflight_complete"])
        self.assertFalse(observed["stdlib_identity_after"])
        self.assertIn("stdlib_identity_after", observed["producer_errors"])
        self.assertIsNotNone(observed["input_digests_after"])
        self.assertEqual(observed["input_digests"], observed["input_digests_after"])
        self.assertEqual(observed["source_before"], observed["source_after"])
        self.assertEqual([event["kind"] for event in observed["events"]], ["start"])
        self.assertEqual(observed["counts"]["testsRun"], 1)
        self.assertEqual(observed["callback_counts"]["startTest"], 1)
        self.assertEqual(observed["super_completed_counts"]["startTest"], 1)
        self.assertFalse(observed["counts_complete"])
        self.assertIn("suite_or_preflight_exception:AttributeError", observed["run_error"])
