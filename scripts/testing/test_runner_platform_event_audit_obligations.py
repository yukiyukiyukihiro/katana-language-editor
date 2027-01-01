"""Typed scalar obligations and explicit preservation of unresolved bindings."""

import unittest

from runner_platform.event_test_support import EventFixture, event


class EventObligationTests(EventFixture, unittest.TestCase):
    def prepare_scalar(self):
        self.fixture_source("  for value in (None, True, 1, '1'):\n   with self.subTest(value=value): pass\n")
        self.prepare()

    def scalar_params(self):
        return [{"value": {"type": "none"}}, {"value": {"type": "bool", "value": True}},
                {"value": {"type": "int", "value": "1"}}, {"value": {"type": "str", "value": "1"}}]

    def sequence(self, subtests):
        return [event("start", source_id=self.source)] + subtests + self.passing()[1:] + [self.terminal()]

    def test_scalar_none_bool_integer_string_bind_exactly(self):
        self.prepare_scalar()
        events = self.sequence([self.subtest(params) for params in self.scalar_params()])
        self.assertIsNone(self.validate(events))
        self.assertFalse((self.root / "body-marker").exists())

    def test_missing_case_is_a_violation_not_a_smaller_required_set(self):
        self.prepare_scalar()
        events = self.sequence([self.subtest(params) for params in self.scalar_params()[:-1]])
        self.assertIn("missing_subtest_case", self.codes(events))

    def test_true_and_integer_one_are_not_interchangeable(self):
        self.fixture_source("  with self.subTest(value=True): pass\n")
        self.prepare()
        events = self.sequence([self.subtest({"value": {"type": "int", "value": "1"}})])
        self.assertTrue({"unexpected_subtest_case", "missing_subtest_case"} <= self.codes(events))

    def test_none_is_not_its_display_string(self):
        self.fixture_source("  with self.subTest(value=None): pass\n")
        self.prepare()
        events = self.sequence([self.subtest({"value": {"type": "str", "value": "None"}})])
        self.assertIn("unexpected_subtest_case", self.codes(events))

    def test_duplicate_typed_case_is_not_collapsed_even_with_failure(self):
        self.prepare_scalar()
        subtests = [self.subtest(params) for params in self.scalar_params()]
        subtests.append(self.subtest(self.scalar_params()[0], outcome="failure"))
        audit = self.inspect(self.sequence(subtests))
        codes = {item.code for item in audit.violations}
        self.assertTrue({"duplicate_subtest_case", "subtest_non_success", "parent_pass_conflict"} <= codes)
        self.assertEqual(sum(item["kind"] == "subtest" for item in audit.events), 5)

    def test_identical_parameters_at_distinct_callsites_are_separate_obligations(self):
        self.fixture_source("  with self.subTest(value=1): pass\n  with self.subTest(value=1): pass\n")
        self.prepare()
        params = {"value": {"type": "int", "value": "1"}}
        self.assertIsNone(self.validate(self.sequence([self.subtest(params, 0), self.subtest(params, 1)])))
        events = self.sequence([self.subtest(params, 0), self.subtest(params, 0)])
        self.assertTrue({"duplicate_subtest_case", "missing_subtest_case"} <= self.codes(events))

    def test_unknown_callsite_and_wrong_context_are_retained_and_rejected(self):
        self.prepare_scalar()
        unknown = self.subtest(self.scalar_params()[0])
        unknown["callsite"] = "99:self.subTest(value=None)"
        wrong = self.subtest(self.scalar_params()[1])
        wrong["context_hash"] = "0" * 64
        audit = self.inspect(self.sequence([unknown, wrong]))
        self.assertTrue({"unknown_subtest_callsite", "subtest_context_mismatch", "missing_subtest_case"}
                        <= {item.code for item in audit.violations})
        self.assertEqual(sum(item["kind"] == "subtest" for item in audit.events), 2)

    def test_failed_subtest_without_parent_outcome_is_valid_failure_diagnostic(self):
        self.fixture_source("  with self.subTest(value=1): pass\n")
        self.prepare()
        subtest = self.subtest({"value": {"type": "int", "value": "1"}}, outcome="failure")
        events = [event("start", source_id=self.source), subtest,
                  event("stop", source_id=self.source), self.terminal()]
        codes = self.codes(events)
        self.assertIn("subtest_non_success", codes)
        self.assertNotIn("missing_outcome", codes)
        self.assertNotIn("parent_pass_conflict", codes)

    def test_subtest_error_and_skip_never_admit_parent_pass(self):
        self.fixture_source("  with self.subTest(value=1): pass\n")
        self.prepare()
        params = {"value": {"type": "int", "value": "1"}}
        for outcome in ("error", "skip"):
            codes = self.codes(self.sequence([self.subtest(params, outcome=outcome)]))
            self.assertTrue({"subtest_non_success", "parent_pass_conflict"} <= codes)

    def test_explicit_description_remains_binding_pending(self):
        self.fixture_source("  with self.subTest(value=object()): pass\n")
        self.prepare()
        events = self.sequence([self.subtest({"value": {"type": "str", "value": "reviewed fixture runtime branch"}})])
        self.assertIn("obligation_binding_pending", self.codes(events))
        obligation = self.policy["sources"][self.source]["subtest_obligations"][0]
        self.assertEqual(obligation["resolution"], "explicit")
        self.assertEqual(obligation["cases"], ["reviewed fixture runtime branch"])

    def test_compound_bytes_and_float_never_gain_unproven_bindings(self):
        self.fixture_source("  with self.subTest(value=[1]): pass\n  with self.subTest(value=(1,)): pass\n"
                            "  with self.subTest(value=b'one'): pass\n  with self.subTest(value=1.5): pass\n")
        self.prepare()
        integer = {"type": "int", "value": "1"}
        values = [{"type": "list", "items": [integer]}, {"type": "tuple", "items": [integer]},
                  {"type": "bytes", "value": "6f6e65"}, {"type": "float", "value": (1.5).hex()}]
        audit = self.inspect(self.sequence([self.subtest({"value": value}, index)
                                            for index, value in enumerate(values)]))
        self.assertEqual(sum(v.code == "obligation_binding_pending" for v in audit.violations), 4)

    def test_subtest_when_no_obligation_exists_is_rejected(self):
        self.prepare()
        invented = event("subtest", source_id=self.source, callsite="0:self.subTest(x=1)",
                         context_hash="0" * 64, params={"x": {"type": "int", "value": "1"}},
                         outcome="pass", detail={})
        self.assertIn("unknown_subtest_callsite", self.codes(self.sequence([invented])))


if __name__ == "__main__":
    unittest.main()
