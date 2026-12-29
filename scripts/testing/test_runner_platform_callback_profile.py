import copy
from dataclasses import replace
import json
import sys
import unittest
from runner_platform import native_reporter as legacy
from runner_platform.native_reporter_values import DEFAULT_LIMITS
from runner_platform import native_callback_fixture_catalog as catalog
from runner_platform.native_callback_test_support import plain
from callback_assertions import CallbackFixture


class CallbackTests(CallbackFixture, unittest.TestCase):
    def test_06_unknown_profile_before_and_during_preserved(self):
        def unrelated_profile(frame, event, arg):
            return None
        fixture = self.fixture()
        try:
            sys.setprofile(unrelated_profile)
            observed = fixture.observe()
            self.refused(observed)
            self.assertIs(sys.getprofile(), unrelated_profile)
            self.assertTrue(observed["restored_identity"])
            self.assertFalse(observed["restore_attempted"])
        finally:
            sys.setprofile(None)
        fixture = self.fixture("profile")
        try:
            observed = fixture.observe()
            self.refused(observed)
            self.assertIs(sys.getprofile(), fixture.loaded[0].module.profile_hook)
            self.assertFalse(observed["restored_identity"])
            self.assertTrue(any(not row["is_none"] for row in observed["profile_none_checks"]))
        finally:
            sys.setprofile(None)

    def test_07_retention_overflow_and_each_buffer_replacement(self):
        limits = dict(DEFAULT_LIMITS, events=2)
        observed = self.fixture("retention").observe(limits=limits)
        self.refused(observed)
        self.assertFalse(observed["result_retention_complete"])
        self.assertEqual(observed["counts"]["errors"], 2)
        self.assertEqual(observed["counts"]["failures"], 1)
        self.assertGreater(sum(row["attempted"] for row in observed["result_counts"].values()),
                           sum(row["retained"] for row in observed["result_counts"].values()))
        self.assertLessEqual(len(observed["result_retained_prefix"]), 2)
        for channel in legacy.CHANNELS:
            with self.subTest(channel=channel):
                fixture = self.fixture("buffer_replace")
                fixture.inject(CHANNEL=channel)
                observed = fixture.observe()
                self.refused(observed)
                self.assertFalse(observed["counts_complete"])
                self.assertFalse(observed["result_counts"][channel]["intact"])

    def test_08_unknown_closure_subtest_and_alias_refused_before_body(self):
        for review in ("subtest", "unused_subtest_alias"):
            observed = self.fixture(review).observe()
            self.refused(observed)
            self.assertEqual(observed["counts"]["testsRun"], 0)
        observed = self.fixture("unexpected_subtest").observe()
        self.refused(observed)
        self.assertIn("outer_subtest_forbidden", " ".join(observed["producer_errors"]))
        fixture = self.fixture(sources={"test_tiny": catalog.sample("        raise AssertionError('unreviewed')\n")})
        observed = fixture.observe()
        self.refused(observed)
        self.assertEqual(observed["counts"]["testsRun"], 0)
        self.assertIn("closure_source", observed["run_error"]["message"])

    def test_09_distinct_result_reentry_refused(self):
        child = self.fixture()
        outer = self.fixture("reentry")
        output = []
        outer.inject(reentry_bridge=catalog.reentry_bridge, REENTRY_BUNDLE=child.kwargs(), REENTRY_OUTPUT=output)
        observed = outer.observe()
        self.complete(observed)
        self.assertEqual(len(output), 1)
        self.refused(output[0])
        self.assertIn("distinct_result", output[0]["run_error"]["message"])
        self.assertEqual(output[0]["counts"]["testsRun"], 0)
        (outer.root / "reentry-full-payload.json").write_text(json.dumps(plain(output[0]), indent=2) + "\n")

    def test_10_placeholder_plan_is_not_shrunk(self):
        fixture = self.fixture("placeholder")
        index = next(index for index, binding in enumerate(fixture.bindings) if "::Sample." in binding.source_id)
        binding = fixture.bindings[index]
        before = copy.deepcopy(fixture.plan)
        observed = fixture.observe(suite=unittest.TestSuite([binding.case]), bindings=[binding],
            unit=dict(mode="discover", script="", source_ids=[binding.source_id]))
        self.complete(observed)
        self.assertEqual(fixture.plan, before)
        self.assertEqual(len(observed["unobserved_native_source_ids"]), 1)
        self.assertFalse(observed["plan_complete"])
        self.assertFalse(observed["execution_success"])
        self.assertFalse(observed["native_receipt_eligible"])

    def test_11_recomputed_policy_plan_source_and_binding(self):
        fixture = self.fixture()
        plan = copy.deepcopy(fixture.plan)
        plan["required_pairs"].clear()
        self.refused(fixture.observe(plan=plan))
        policy = copy.deepcopy(fixture.policy)
        policy["sources"].clear()
        self.refused(fixture.observe(policy=policy))
        fixture = self.fixture()
        binding = fixture.bindings[0]
        binding.function.__code__ = binding.code.replace()
        self.refused(fixture.observe())

    def test_12_input_mutation_and_missing_notifications(self):
        fixture = self.fixture("input_change")
        fixture.inject(MUTABLE_POLICY=fixture.policy)
        observed = fixture.observe()
        self.refused(observed)
        self.assertFalse(observed["postflight_complete"])
        observed = self.fixture("stop").observe()
        self.refused(observed)
        self.assertTrue(observed["unobserved_native_source_ids"])
