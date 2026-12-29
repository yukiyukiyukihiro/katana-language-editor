"""Pure splitting regressions for the sealed Windows NTFS domain."""

import contextlib
import copy
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

from runner_platform import normal_unit as normal
from runner_platform import windows_ntfs_unit as windows
from runner_platform.common import InventoryError, digest, packed
from ntfs_domain_fixture import ROOT, assignment, fixture
from ntfs_execution_fixture import NtfsExecution


class WindowsNtfsDomainTests(NtfsExecution, unittest.TestCase):
    def test_exact1_extracts_only_new_source_and_preserves_remainder_identity_order(self):
        plan, inventory, policy, remainder = self.split("windows")
        self.assertEqual(plan["selected"], [windows.SOURCE_ID])
        self.assertEqual(plan["required_pairs"], [[windows.SOURCE_ID, "windows"]])
        self.assertEqual(list(plan["new_suite"]), self.cases[-1:])
        self.assertEqual(list(remainder), self.cases[:-1])
        self.assertTrue(all(case is original for case, original in zip(remainder, self.cases[:-1])))
        self.assertEqual([row["source_id"] for row in inventory["rows"]],
                         [row["source_id"] for row in self.inventory["rows"][:-1]])
        self.assertTrue(all(row is original for row, original in zip(inventory["rows"], self.inventory["rows"][:-1])))
        self.assertTrue(all(policy["sources"][source] is self.policy["sources"][source]
                            for source in policy["sources"]))

    def test_wrong_id_rejected(self):
        source = self.inventory["rows"][-1]["source_id"]
        wrong = source.replace(windows.METHOD, "test_wrong")
        self.inventory["rows"][-1]["source_id"] = wrong
        self.policy["sources"][wrong] = self.policy["sources"].pop(source)
        self.observed[-1]["definition_qualname"] = wrong.split("::", 1)[1]
        self.observed[-1]["method"] = "test_wrong"
        with self.assertRaises(InventoryError):
            self.split()

    def test_duplicate_source_rejected(self):
        self.inventory["rows"].append(dict(self.inventory["rows"][-1]))
        with self.assertRaises(InventoryError):
            self.split()

    def test_missing_source_rejected(self):
        self.inventory["rows"].pop()
        self.policy["sources"].pop(windows.SOURCE_ID)
        with self.assertRaises(InventoryError):
            self.split()

    def test_wrong_policy_rejected(self):
        self.policy["sources"][windows.SOURCE_ID]["required_os"] = ["linux"]
        with self.assertRaises(InventoryError):
            self.split()

    def test_source_hash_drift_rejected(self):
        with patch.object(windows, "SOURCE_SHA256", "0" * 64):
            with self.assertRaises(InventoryError):
                self.split()

    def test_skip_declaration_rejected(self):
        self.observed[-1]["skipped"] = True
        with self.assertRaises(InventoryError):
            self.split()

    def test_macos_records_explicit_not_required_zero(self):
        plan, *_rest = self.split("macos")
        with tempfile.TemporaryDirectory() as directory:
            record = windows.run_domain(ROOT, Path(directory), "macos", plan)
        self.assertEqual(record["kind"], "windows-ntfs-not-required")
        self.assertEqual(record["tests_run"], 0)
        self.assertEqual(record["completed_pairs"], [])
        self.assertEqual(record["skips"], 0)

    def test_real_macos_child_refuses_before_source_discovery(self):
        with patch.object(windows, "host_os", return_value="macos"), \
                patch.object(windows, "build_inventory", side_effect=AssertionError("discovery")):
            with self.assertRaises(InventoryError):
                windows.child(ROOT, ROOT / "unused.json")

    def test_child_output_separation_preserves_following_resolver_pure_unit(self):
        self.assert_child_output_separation_preserves_following_resolver_pure_unit()

    def test_child_output_reuse_fails_closed_and_preserves_evidence_pure_unit(self):
        self.assert_child_output_reuse_fails_closed_and_preserves_evidence_pure_unit()


    def test_record_bool_float_and_wrong_counters_rejected(self):
        self.reject_fields([(field, value) for field in ("tests_run", "skips")
                            for value in (True, False, 0.0, 1.0, -1, 2, None)])

    def test_record_success_with_failures_or_errors_rejected(self):
        self.reject_fields([(field, value) for field in ("failures", "errors")
                            for value in ([{"id": "contradictory failure"}], 0, None, ())])

    def test_record_started_missing_duplicate_foreign_rejected(self):
        domain, record = self.record()
        for started in ([], record["started"] * 2, ["foreign.runtime"], None):
            with self.subTest(started=started), self.assertRaises(InventoryError):
                windows._verify_record(domain, dict(record, started=started))
        for system in ("macos", "linux"):
            domain, record = self.record(system)
            with self.assertRaises(InventoryError):
                windows._verify_record(domain, dict(record, started=[self.cases[-1].id()]))

    def test_record_subtests_dynamic_and_pending_rejected(self):
        self.reject_fields([(field, value) for field in
                            ("subtests", "dynamic_groups", "pending_subtest_obligations")
                            for value in ([{"unexpected": True}], None, ())] +
                           [("subtest_binding_complete", value) for value in (False, 1, None)])

    def test_record_native_or_e2e_promotion_rejected(self):
        self.reject_fields([(field, value) for field in ("native", "e2e") for value in (True, 0, None)])

    def test_record_incomplete_duplicate_foreign_completed_pairs_rejected(self):
        domain, record = self.record()
        for pairs in ([], record["completed_pairs"] * 2, [[windows.SOURCE_ID, "macos"]]):
            with self.subTest(pairs=pairs), self.assertRaises(InventoryError):
                windows._verify_record(domain, dict(record, completed_pairs=pairs))

    def test_actual_nonwindows_child_and_standalone_refuse_before_admission(self):
        if windows.host_os() == "windows":
            self.assertEqual(windows.host_os(), "windows")
            return
        with (patch.object(windows, "admission", side_effect=AssertionError("admission")),
              patch.object(windows, "build_inventory", side_effect=AssertionError("inventory")),
              patch.object(sys, "argv", ["windows_ntfs_unit.py"])):
            with self.assertRaisesRegex(InventoryError, "Windows host"):
                windows.child(ROOT, ROOT / "unused.json")
            with self.assertRaisesRegex(InventoryError, "Windows host"):
                windows.main()

    def test_real_discovery_split_preserves_ast_objects_and_order_without_running_bodies(self):
        self.assert_real_discovery_split_preserves_ast_objects_and_order_without_running_bodies()


    def test_child_admission_before_after_contract_pure_unit(self):
        for drift in (False, True):
            with self.subTest(drift=drift):
                self.admission_unit(False, drift)

    def test_standalone_admission_before_after_contract_pure_unit(self):
        for drift in (False, True):
            with self.subTest(drift=drift):
                self.admission_unit(True, drift)

    def test_normal_main_splits_then_runs_the_windows_domain_before_dispatch(self):
        self.assert_normal_main_splits_then_runs_the_windows_domain_before_dispatch()


if __name__ == "__main__":
    unittest.main()
