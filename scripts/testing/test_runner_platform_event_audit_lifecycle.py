"""Preserve failure callbacks and accumulate all lifecycle violations."""

import unittest

from runner_platform.common import packed
from runner_platform.event_audit import inspect_events
from runner_platform.event_test_support import EventFixture, FAILURE_DETAIL, event


class EventLifecycleTests(EventFixture, unittest.TestCase):
    def test_sequence_is_semantic_and_all_later_failures_are_preserved(self):
        self.prepare()
        events = self.passing() + [self.terminal()]
        envelope = self.envelope(events)
        envelope["events"][0]["seq"] = 7
        envelope["events"][1].update(outcome="error", detail=dict(FAILURE_DETAIL))
        audit = inspect_events(self.inventory, self.policy, self.plan, self.collection, packed(envelope))
        self.assertEqual(len(audit.events), 4)
        self.assertEqual(audit.events[0]["seq"], 7)
        self.assertTrue({"sequence_mismatch", "outcome_non_success"} <= {v.code for v in audit.violations})

    def test_multiple_identical_cleanup_errors_do_not_overwrite_failure(self):
        self.prepare()
        events = [event("start", source_id=self.source)]
        for outcome in ("failure", "error", "error", "error"):
            events.append(event("outcome", source_id=self.source, outcome=outcome, detail=dict(FAILURE_DETAIL)))
        events += [event("stop", source_id=self.source), self.terminal()]
        audit = self.inspect(events)
        self.assertEqual([item["outcome"] for item in audit.events if item["kind"] == "outcome"],
                         ["failure", "error", "error", "error"])
        self.assertEqual(sum(v.code == "outcome_non_success" for v in audit.violations), 4)

    def test_duplicate_start_stop_and_parent_pass_are_rejected(self):
        self.prepare()
        passing = self.passing()
        events = [passing[0], passing[0], passing[1], passing[1], passing[2], passing[2], self.terminal()]
        self.assertTrue({"duplicate_start", "concurrent_start", "duplicate_stop", "parent_pass_count"}
                        <= self.codes(events))

    def test_outcomes_before_start_after_stop_and_end_are_not_discarded(self):
        self.prepare()
        passing = self.passing()
        events = [passing[1]] + passing + [passing[1], self.terminal(), passing[1]]
        audit = self.inspect(events)
        self.assertEqual(len(audit.events), len(events))
        self.assertTrue({"inactive_outcome", "event_after_end", "end_not_last"}
                        <= {v.code for v in audit.violations})

    def test_duplicate_end_and_missing_end_are_semantic(self):
        self.prepare()
        self.assertIn("incomplete_stream", self.codes(self.passing()))
        self.assertTrue({"duplicate_end", "event_after_end"}
                        <= self.codes(self.passing() + [self.terminal(), self.terminal()]))
        self.assertTrue({"missing_start", "missing_stop", "missing_outcome", "incomplete_stream"}
                        <= self.codes([]))

    def test_cancellation_and_timeout_do_not_synthesize_stop(self):
        self.prepare()
        for reason in ("cancelled", "timeout", "producer_error"):
            events = [event("start", source_id=self.source), event("end", reason=reason)]
            audit = self.inspect(events)
            self.assertEqual([item["kind"] for item in audit.events], ["start", "end"])
            self.assertTrue({"stream_non_success", "missing_stop", "missing_outcome"}
                            <= {v.code for v in audit.violations})

    def test_class_module_runner_errors_preserve_missing_tests(self):
        self.prepare()
        owners = (("module", self.source.split("::")[0]),
                  ("class", self.source.rsplit(".", 1)[0]), ("runner", "runner"))
        events = [event("harness", scope=scope, owner=owner, outcome="error", detail=dict(FAILURE_DETAIL))
                  for scope, owner in owners] + [self.terminal()]
        audit = self.inspect(events)
        codes = {v.code for v in audit.violations}
        self.assertTrue({"harness_non_success", "missing_start", "missing_stop"} <= codes)
        self.assertNotIn("unknown_harness_owner", codes)
        self.assertEqual([item["kind"] for item in audit.events], ["harness"] * 3 + ["end"])

    def test_harness_after_stop_and_unknown_skip_owner_remain_non_success(self):
        self.prepare()
        events = self.passing() + [event("harness", scope="class", owner="unknown", outcome="skip",
                                        detail=dict(reason="class skipped")), self.terminal()]
        self.assertTrue({"harness_non_success", "unknown_harness_owner"} <= self.codes(events))

    def test_all_parent_non_success_outcomes_conflict_with_pass(self):
        self.prepare()
        events = self.passing()[:-1]
        for outcome in ("failure", "error", "skip", "expected_failure", "unexpected_success"):
            detail = {} if outcome == "unexpected_success" else dict(FAILURE_DETAIL)
            if outcome == "skip":
                detail = dict(reason="skipped")
            events.append(event("outcome", source_id=self.source, outcome=outcome, detail=detail))
        events += [event("stop", source_id=self.source), self.terminal()]
        self.assertTrue({"outcome_non_success", "parent_pass_conflict"} <= self.codes(events))

    def test_unknown_id_membership_is_semantic_not_malformed(self):
        self.prepare()
        unknown = self.source.replace("test_one", "test_unknown")
        events = self.passing(unknown) + self.passing() + [self.terminal()]
        audit = self.inspect(events)
        self.assertEqual(len(audit.events), 7)
        self.assertIn("unknown_source_id", {v.code for v in audit.violations})

    def test_concurrent_different_native_sources_are_rejected(self):
        self.write("test_second.py", "import unittest\nclass Second(unittest.TestCase):\n def test_one(self): pass\n")
        self.prepare()
        sources = [source for source, _ in self.plan["required_pairs"]]
        first, second = self.passing(sources[0]), self.passing(sources[1])
        events = [first[0], second[0], second[1], second[2], first[1], first[2], self.terminal()]
        self.assertTrue({"concurrent_start", "inactive_outcome", "inactive_stop"} <= self.codes(events))

    def test_collected_foreign_id_is_never_a_native_skip_or_pass(self):
        self.write("test_foreign.py", "import unittest\nclass Foreign(unittest.TestCase):\n def test_one(self): pass\n")
        foreign = "scripts/testing/test_foreign.py::Foreign.test_one"
        self.prepare(foreign_source=foreign)
        events = self.passing(foreign) + self.passing() + [self.terminal()]
        self.assertIn("foreign_source_id", self.codes(events))
        self.assertIsNone(self.validate(self.passing() + [self.terminal()]))


if __name__ == "__main__":
    unittest.main()
