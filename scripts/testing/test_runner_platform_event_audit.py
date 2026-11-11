"""Passive audit integration; structural event success is not execution proof."""

from dataclasses import FrozenInstanceError
import unittest

from runner_platform.common import InventoryError, digest, packed
from runner_platform.event_audit import inspect_events, validate_events
from runner_platform.event_records import EventAudit, EventClaimRejected, Violation
from runner_platform.event_test_support import EventFixture, event


class EventAuditTests(EventFixture, unittest.TestCase):
    def test_real_childless_collection_and_structural_events_return_none_only(self):
        self.prepare()
        events = self.passing() + [self.terminal()]
        raw = packed(self.envelope(events))
        audit = inspect_events(self.inventory, self.policy, self.plan, self.collection, raw)
        self.assertEqual(audit.raw_sha256, digest(raw))
        self.assertEqual(audit.violations, ())
        self.assertIsNone(self.validate(events))
        self.assertEqual(set(audit.__slots__), {"raw_sha256", "events", "violations"})
        self.assertTrue(self.collection["collection_only"])
        self.assertFalse((self.root / "body-marker").exists())

    def test_audit_events_and_violations_are_deeply_immutable(self):
        detail = dict(reason="original")
        original = dict(seq=0, kind="outcome", detail=detail, params={"x": {"items": [1]}})
        sequences, sources = [0], ["original"]
        violation = Violation("failure", sequences, sources)
        audit = EventAudit("0" * 64, [original], [violation])
        detail["reason"], sequences[0], sources[0] = "changed", 9, "changed"
        self.assertEqual(audit.events[0]["detail"]["reason"], "original")
        self.assertEqual(audit.violations[0].event_seqs, (0,))
        self.assertEqual(audit.violations[0].source_ids, ("original",))
        with self.assertRaises(TypeError):
            audit.events[0]["params"]["x"]["items"][0] = 2
        with self.assertRaises(TypeError):
            audit.events[0]["detail"]["reason"] = "changed"
        with self.assertRaises(FrozenInstanceError):
            audit.raw_sha256 = "1" * 64
        with self.assertRaises(FrozenInstanceError):
            violation.code = "changed"

    def test_rejection_retains_entire_audit_and_sha(self):
        self.prepare()
        events = [event("start", source_id=self.source), event("end", reason="timeout")]
        with self.assertRaises(EventClaimRejected) as caught:
            self.validate(events)
        audit = caught.exception.audit
        self.assertEqual(len(audit.events), 2)
        self.assertIn(audit.raw_sha256, str(caught.exception))
        self.assertIn("missing_stop", {item.code for item in audit.violations})

    def test_malformed_input_and_join_failures_carry_raw_sha(self):
        self.prepare()
        raw = b'{"schema_version":1,"schema_version":1}'
        with self.assertRaises(InventoryError) as caught:
            inspect_events(self.inventory, self.policy, self.plan, self.collection, raw)
        self.assertIn(digest(raw), str(caught.exception))
        raw = packed(self.envelope(self.passing() + [self.terminal()]))
        self.collection["python"] = "foreign-python"
        with self.assertRaises(InventoryError) as caught:
            validate_events(self.inventory, self.policy, self.plan, self.collection, raw)
        self.assertIn(digest(raw), str(caught.exception))

    def test_public_apis_have_exact_five_arguments(self):
        import inspect
        expected = ["inventory", "policy", "plan", "collection", "raw"]
        self.assertEqual(list(inspect.signature(inspect_events).parameters), expected)
        self.assertEqual(list(inspect.signature(validate_events).parameters), expected)

    def test_freezing_rejects_unrepresentable_mutable_values(self):
        with self.assertRaises(InventoryError):
            EventAudit("0" * 64, [{"mutable": set()}], [])

    def test_passive_modules_have_no_launch_or_test_runner_import(self):
        import ast
        from pathlib import Path
        names = ("event_audit", "event_records", "event_join", "event_lifecycle",
                 "event_obligations", "event_obligation_cases")
        forbidden = {"native", "reporter", "collection_child", "collection_bootstrap", "collection_test_support",
                     "subprocess", "workspace_content_oracle_process"}
        for name in names:
            tree = ast.parse((Path(__file__).parent / "runner_platform" / (name + ".py")).read_bytes())
            modules = [node.module for node in ast.walk(tree) if isinstance(node, ast.ImportFrom)]
            modules.extend(alias.name for node in ast.walk(tree) if isinstance(node, ast.Import) for alias in node.names)
            self.assertFalse(forbidden & set(modules))


if __name__ == "__main__":
    unittest.main()
