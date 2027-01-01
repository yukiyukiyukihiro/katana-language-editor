"""Independent static snapshot joins over real tiny collection inputs."""

import copy
import unittest

from runner_platform.common import InventoryError, digest, packed
from runner_platform.event_audit import inspect_events
from runner_platform.event_test_support import EventFixture


class EventJoinTests(EventFixture, unittest.TestCase):
    def assert_join_rejected(self):
        raw = packed(self.envelope(self.passing() + [self.terminal()]))
        with self.assertRaises(InventoryError) as caught:
            inspect_events(self.inventory, self.policy, self.plan, self.collection, raw)
        self.assertIn(digest(raw), str(caught.exception))

    def test_required_id_same_count_replacement_is_rejected(self):
        self.prepare()
        self.collection["collected_source_ids"] = [self.source.replace("test_one", "test_other")]
        self.assert_join_rejected()

    def test_missing_and_duplicate_collected_ids_are_rejected(self):
        self.prepare()
        self.collection["collected_source_ids"] = []
        self.assert_join_rejected()
        self.collection["collected_source_ids"] = [self.source, self.source]
        self.assert_join_rejected()

    def test_current_policy_and_plan_are_recomputed_not_self_reported(self):
        self.prepare()
        original = copy.deepcopy(self.plan)
        self.plan["foreign_pairs"].pop()
        self.assert_join_rejected()
        self.plan = original
        self.policy["sources"][self.source]["required_os"] = [self.plan["host_os"]]
        self.policy["sources"][self.source]["positive_os"] = [self.plan["host_os"]]
        self.assert_join_rejected()

    def test_source_drift_and_foreign_assignment_deletion_are_rejected(self):
        self.prepare()
        original = copy.deepcopy(self.collection)
        self.collection["source_before"] = "0" * 64
        self.collection["source_after"] = "0" * 64
        self.assert_join_rejected()
        self.collection = original
        self.collection["foreign_assignments"].pop()
        self.assert_join_rejected()

    def test_candidate_hash_alias_method_and_skip_are_rejoined(self):
        self.prepare()
        original = copy.deepcopy(self.collection["candidates"][0])
        for field, value in (("definition_hash", "0" * 64), ("runtime_id", "foreign.Sample.test_one"),
                             ("method", "test_other"), ("skipped", True), ("expected_failure", True)):
            self.collection["candidates"][0] = dict(original, **{field: value})
            self.assert_join_rejected()

    def test_unknown_and_duplicate_candidates_are_rejected(self):
        self.prepare()
        original = copy.deepcopy(self.collection["candidates"])
        self.collection["candidates"].append(copy.deepcopy(original[0]))
        self.assert_join_rejected()
        self.collection["candidates"] = original
        self.collection["candidates"][0]["definition_qualname"] = "Other.test_one"
        self.assert_join_rejected()

    def test_child_domain_duplicate_script_and_stream_digest_are_rejected(self):
        self.prepare()
        original = copy.deepcopy(self.collection["children"])
        self.collection["children"].append(copy.deepcopy(original[0]))
        self.assert_join_rejected()
        self.collection["children"] = copy.deepcopy(original)
        self.collection["children"][0]["script"] = "scripts/testing/test_sample.py"
        self.assert_join_rejected()
        self.collection["children"] = original
        self.collection["children"][0]["stdout_sha256"] = "0" * 64
        self.assert_join_rejected()

    def test_every_envelope_digest_os_and_python_are_bound(self):
        self.prepare()
        original = self.envelope(self.passing() + [self.terminal()])
        for field in ("source_digest", "inventory_digest", "policy_digest", "plan_digest", "collection_digest"):
            changed = dict(original, **{field: "0" * 64})
            with self.assertRaises(InventoryError):
                inspect_events(self.inventory, self.policy, self.plan, self.collection, packed(changed))
        for field, value in (("host_os", "windows" if self.plan["host_os"] != "windows" else "linux"),
                             ("python", "other-python")):
            with self.assertRaises(InventoryError):
                inspect_events(self.inventory, self.policy, self.plan, self.collection,
                               packed(dict(original, **{field: value})))

    def test_real_main_child_alias_is_required_only_on_native_os(self):
        self.prepare(main=True)
        events = []
        for source, _ in self.plan["required_pairs"]:
            events.extend(self.passing(source))
        self.assertIsNone(self.validate(events + [self.terminal()]))
        original = copy.deepcopy(self.collection["children"])
        self.collection["children"].append(dict(original[0], mode="main_only", script="unknown.py"))
        self.assert_join_rejected()
        self.assertFalse((self.root / "body-marker").exists())

    def test_collection_cannot_be_relabelled_as_execution_receipt(self):
        self.prepare()
        self.collection["kind"] = "native_execution"
        self.assert_join_rejected()


if __name__ == "__main__":
    unittest.main()
