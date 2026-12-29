"""Reviewed tiny real tempFS fixtures, exclusively same-process observer units."""

import unittest
from runner_platform.event_lifecycle import lifecycle_violations
from runner_platform.event_obligations import obligation_violations
from native_reporter_test_fixture import Fixture, sample, plain
from native_reporter_assertions import ReporterFixture


class NativeReporterTests(ReporterFixture, unittest.TestCase):
    def test_actual_success_deep_immutable_and_source_identity(self):
        fixture = self.fixture()
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual([item["kind"] for item in observed["events"]], ["start", "outcome", "stop", "end"])
        self.assertEqual(observed["counts"]["testsRun"], 1)
        self.assertEqual(observed["source_before"], observed["source_after"])
        self.assertEqual(observed["method_identity_before"], (True,))
        self.assertEqual(observed["method_identity_after"], (True,))
        with self.assertRaises(TypeError):
            observed["counts"]["testsRun"] = 9
        with self.assertRaises(TypeError):
            observed["events"][0]["kind"] = "forged"
        self.assertNotIn("native_execution_receipt", observed)
        self.assertNotIn("collection_digest", observed)
        fixture.unit["source_ids"].clear()
        self.assertEqual(len(observed["unit"]["source_ids"]), 1)

    def test_body_failure_teardown_and_lifo_duplicate_cleanup(self):
        fixture = self.fixture(sample("  self.addCleanup(self.boom, 'same')\n  self.addCleanup(self.boom, 'same')\n  self.fail('body')\n",
            after=" def boom(self, message): raise RuntimeError(message)\n def tearDown(self): raise RuntimeError('teardown')\n"))
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual([item.get("outcome", item["kind"]) for item in observed["events"]],
                         ["start", "failure", "error", "error", "error", "stop", "end"])
        self.assertEqual(observed["counts"]["failures"], 1)
        self.assertEqual(observed["counts"]["errors"], 3)
        events = plain(observed["events"])
        codes = {item.code for item in lifecycle_violations(fixture.inventory, fixture.plan, events)}
        self.assertTrue(codes)

    def test_setup_error_does_not_run_body_or_teardown(self):
        fixture = self.fixture(sample("  raise AssertionError('body must not run')\n",
            after=" def setUp(self): raise RuntimeError('setup')\n def tearDown(self): raise AssertionError('teardown must not run')\n"))
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual(observed["counts"]["errors"], 1)
        self.assertEqual(observed["counts"]["failures"], 0)
        self.assertEqual(observed["events"][1]["detail"]["message"], "setup")

    def test_nested_same_line_nonascii_typed_order(self):
        fixture = self.fixture(sample("  shared = [1]\n  with self.subTest(outer=1, shadow=0):\n   with self.subTest(shadow=2, inner=(True, 1, [1], b'\\x00\\xff', 1.5, float('nan'), float('inf'), -float('inf'), shared, shared)):\n    pass\n  label = '日本語'; a = self.subTest(same=1); b = self.subTest(same=1)\n  with b: pass\n  with a: pass\n"))
        observed = fixture.observe()
        self.complete(observed)
        subs = [item for item in observed["events"] if item["kind"] == "subtest"]
        self.assertEqual(len(subs), 4)
        self.assertEqual(list(subs[0]["params"]), ["shadow", "inner", "outer"])
        self.assertEqual(subs[0]["params"]["shadow"]["value"], "2")
        types = [item["type"] for item in subs[0]["params"]["inner"]["items"]]
        self.assertEqual(types[:6], ["bool", "int", "list", "bytes", "float", "float"])
        self.assertEqual([item["value"] for item in subs[0]["params"]["inner"]["items"][5:8]], ["nan", "+inf", "-inf"])
        self.assertNotEqual(subs[2]["callsite"], subs[3]["callsite"])
        self.assertEqual(observed["usage"]["helpers"], 4)
        self.assertEqual(observed["usage"]["constructors"], 4)
        codes = {item.code for item in obligation_violations(fixture.inventory, fixture.policy, fixture.plan, plain(observed["events"]))}
        self.assertIn("obligation_binding_pending", codes)

    def test_unused_helper_is_not_a_missing_callback(self):
        fixture = self.fixture(sample("  unused = self.subTest(value=1)\n"))
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual(observed["contexts"][0]["entered"], False)
        self.assertEqual(observed["contexts"][0]["constructed"], False)
        self.assertFalse(any(item["kind"] == "subtest" for item in observed["events"]))

    def test_nested_failure_does_not_synthesize_parent_outcome(self):
        fixture = self.fixture(sample("  with self.subTest(outer=1):\n   with self.subTest(inner=2):\n    self.fail('inside')\n"))
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual([item["kind"] for item in observed["events"]], ["start", "subtest", "stop", "end"])
        self.assertEqual(observed["counts"]["failures"], 1)
        self.assertEqual([item["notified"] for item in observed["contexts"]], [False, True])

    def test_subtest_skip_and_outer_absence(self):
        fixture = self.fixture(sample("  with self.subTest(outer=1):\n   with self.subTest(inner=2):\n    self.skipTest('inside')\n"))
        observed = fixture.observe()
        self.complete(observed)
        subs = [item for item in observed["events"] if item["kind"] == "subtest"]
        self.assertEqual(len(subs), 1)
        self.assertEqual(subs[0]["outcome"], "skip")
        self.assertEqual(observed["counts"]["skipped"], 1)

    def test_expected_failure_subtest_has_no_invented_notification(self):
        fixture = self.fixture(sample("  with self.subTest(value=1):\n   self.fail('expected')\n", decorators=" @unittest.expectedFailure\n"))
        observed = fixture.observe()
        self.complete(observed)
        self.assertEqual(observed["counts"]["expectedFailures"], 1)
        self.assertEqual(observed["events"][1]["outcome"], "expected_failure")
        self.assertFalse(observed["contexts"][0]["notified"])

    def test_unexpected_success_is_not_pass(self):
        observed = self.fixture(sample(decorators=" @unittest.expectedFailure\n")).observe()
        self.complete(observed)
        self.assertEqual(observed["counts"]["unexpectedSuccesses"], 1)
        self.assertEqual(observed["events"][1]["outcome"], "unexpected_success")

    def test_regular_skip_is_not_subtest_or_pass(self):
        observed = self.fixture(sample("  self.skipTest('regular')\n")).observe()
        self.complete(observed)
        self.assertEqual(observed["events"][1]["outcome"], "skip")
        self.assertEqual(observed["events"][1]["kind"], "outcome")
