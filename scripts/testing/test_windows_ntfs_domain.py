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

ROOT = Path(__file__).resolve().parents[2]


def assignment():
    return dict(windows.ASSIGNMENT)


def fixture():
    rows, sources, observed, cases = [], {}, [], []
    for number in range(2):
        source = f"scripts/testing/test_old_{number}.py::OldTests.test_case_{number}"
        runtime = f"test_old_{number}.OldTests.test_case_{number}"
        rows.append(dict(source_id=source, definition_hash="0" * 64, collection_mode="discover",
                         runtime_aliases=[], subtest_obligations=[]))
        sources[source] = dict(classification="P", required_os=["linux", "macos", "windows"],
                               positive_os=["linux", "macos", "windows"], negative_os=[], subtest_obligations=[])
        observed.append(dict(definition_file=source.split("::")[0], definition_qualname=source.split("::")[1],
                             definition_hash="0" * 64, method=source.rsplit(".", 1)[1], runtime_id=runtime,
                             skipped=False, expected_failure=False))
        case = unittest.FunctionTestCase(lambda: None)
        case.id = lambda value=runtime: value
        cases.append(case)
    rows.append(dict(source_id=windows.SOURCE_ID, definition_hash="0" * 64, collection_mode="discover",
                     runtime_aliases=[], subtest_obligations=[]))
    sources[windows.SOURCE_ID] = assignment()
    runtime = "test_kle_host_workflow_fs." + windows.SOURCE_ID.split("::", 1)[1]
    observed.append(dict(definition_file=windows.FILE, definition_qualname=windows.SOURCE_ID.split("::", 1)[1],
                         definition_hash="0" * 64, method=windows.METHOD, runtime_id=runtime,
                         skipped=False, expected_failure=False))
    case = unittest.FunctionTestCase(lambda: None)
    case.id = lambda value=runtime: value
    cases.append(case)
    manifest = [dict(path=path, sha256="0" * 64) for path in sorted({row["source_id"].split("::")[0] for row in rows})]
    return (dict(schema_version=1, rows=rows, source_manifest=manifest, source_digest=digest(packed(manifest))),
            dict(schema_version=1, sources=sources), observed, cases)


class WindowsNtfsDomainTests(unittest.TestCase):
    def setUp(self):
        self.inventory, self.policy, self.observed, self.cases = fixture()

    def split(self, system="macos"):
        with patch.object(normal, "candidates", return_value=self.observed):
            return windows.split(self.inventory, self.policy, self.cases, ROOT, system)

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
        domain, record = self.record()
        resolver_record = {"kind": "resolver-preserved", "tests_run": 166}
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            launches = []

            def launch(root, output, system, module, flag, result_name):
                launches.append((root, output, system, module, flag, result_name))
                for name in ("stdout.raw", "stderr.raw", "context.json", "output.json", result_name):
                    with (output / name).open("xb") as stream:
                        stream.write(module.encode())
                return record if module == "runner_platform.windows_ntfs_unit" else resolver_record

            with patch.object(normal, "launch_bounded", side_effect=launch):
                self.assertIs(windows.run_domain(ROOT, directory, "windows", domain), record)
                self.assertIs(normal.launch_resolver(ROOT, directory, "windows"), resolver_record)
            child = directory / "windows-ntfs-child"
            self.assertEqual(launches, [
                (ROOT, child, "windows", "runner_platform.windows_ntfs_unit",
                 "--windows-ntfs-child", "windows-ntfs-result.json"),
                (ROOT, directory, "windows", "runner_platform.normal_unit",
                 "--resolver-child", "resolver-result.json"),
            ])
            for name in ("stdout.raw", "stderr.raw", "context.json", "output.json"):
                self.assertEqual((child / name).read_bytes(), b"runner_platform.windows_ntfs_unit")
                self.assertEqual((directory / name).read_bytes(), b"runner_platform.normal_unit")
            self.assertEqual((child / "windows-ntfs-result.json").read_bytes(),
                             b"runner_platform.windows_ntfs_unit")
            self.assertEqual((directory / "resolver-result.json").read_bytes(),
                             b"runner_platform.normal_unit")

    def test_child_output_reuse_fails_closed_and_preserves_evidence_pure_unit(self):
        domain, record = self.record()
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            child = directory / "windows-ntfs-child"

            def launch(root, output, system, module, flag, result_name):
                self.assertEqual(output, child)
                for name in ("stdout.raw", "stderr.raw", "context.json", "output.json", result_name):
                    with (output / name).open("xb") as stream:
                        stream.write(b"original evidence")
                return record

            with patch.object(normal, "launch_bounded", side_effect=launch) as boundary:
                self.assertIs(windows.run_domain(ROOT, directory, "windows", domain), record)
                before = {path.name: path.read_bytes() for path in child.iterdir()}
                with self.assertRaises(FileExistsError):
                    windows.run_domain(ROOT, directory, "windows", domain)
                self.assertEqual(boundary.call_count, 1)
            self.assertEqual({path.name: path.read_bytes() for path in child.iterdir()}, before)
            self.assertEqual(set(before), {"stdout.raw", "stderr.raw", "context.json",
                                           "output.json", "windows-ntfs-result.json"})

    def record(self, system="windows"):
        domain, *_rest = self.split(system)
        record = {key: domain[key] for key in ("host_os", "required_pairs", "selected", "not_required")}
        record.update(kind="windows-ntfs-domain-only" if domain["selected"] else "windows-ntfs-not-required",
                      success=True, tests_run=len(domain["selected"]), skips=0,
                      completed_pairs=[[source, system] for source in domain["selected"]],
                      started=[self.cases[-1].id()] if domain["selected"] else [],
                      failures=[], errors=[], subtests=[], dynamic_groups=[], pending_subtest_obligations=[],
                      subtest_binding_complete=True, native=False, e2e=False)
        return domain, record

    def reject_fields(self, mutations):
        for system in ("windows", "macos", "linux"):
            domain, record = self.record(system)
            windows._verify_record(domain, record)
            for field, value in mutations:
                with self.subTest(system=system, field=field, value=value):
                    malformed = copy.deepcopy(record)
                    malformed[field] = value
                    with self.assertRaises(InventoryError):
                        windows._verify_record(domain, malformed)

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
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source = root / windows.FILE
            source.parent.mkdir(parents=True)
            source.write_bytes((ROOT / windows.FILE).read_bytes())
            inventory = windows.build_inventory(root)
        self.assertEqual([entry["path"] for entry in inventory["source_manifest"]], [windows.FILE])
        rows = [row for row in inventory["rows"] if row["source_id"].split("::")[0] == windows.FILE]
        inventory = dict(inventory, rows=rows)
        policy = dict(schema_version=1, sources={row["source_id"]: (
            copy.deepcopy(windows.ASSIGNMENT) if row["source_id"] == windows.SOURCE_ID else
            dict(classification="P", required_os=["linux", "macos", "windows"],
                 positive_os=["linux", "macos", "windows"], negative_os=[], subtest_obligations=[]))
            for row in rows})
        suite = normal.discover(ROOT, Path(windows.FILE).name)
        cases = list(normal.flatten(suite))
        observed = normal.candidates(suite, ROOT)
        ids = [item["definition_file"] + "::" + item["definition_qualname"] for item in observed]
        self.assertEqual(len(cases), 6)
        self.assertEqual(set(ids), {row["source_id"] for row in rows})
        hashes = {row["source_id"]: row["definition_hash"] for row in rows}
        self.assertEqual(hashes[windows.SOURCE_ID], windows.METHOD_AST_SHA256)
        for item, source in zip(observed, ids):
            self.assertEqual(item["definition_hash"], hashes[source])
        plan, remaining, assignments, remainder = windows.split(inventory, policy, suite, ROOT, "macos")
        self.assertEqual(plan["selected"], [])
        self.assertEqual(plan["not_required"], [windows.SOURCE_ID])
        self.assertEqual(plan["required_pairs"], [[windows.SOURCE_ID, "windows"]])
        self.assertEqual(list(plan["new_suite"]), [])
        expected = [case for case, source in zip(cases, ids) if source != windows.SOURCE_ID]
        self.assertEqual(len(list(remainder)), 5)
        self.assertTrue(all(left is right for left, right in zip(remainder, expected)))
        self.assertEqual([row["source_id"] for row in remaining["rows"]],
                         [row["source_id"] for row in rows if row["source_id"] != windows.SOURCE_ID])
        for row in remaining["rows"]:
            self.assertIs(row, next(original for original in rows if original["source_id"] == row["source_id"]))
            self.assertIs(assignments["sources"][row["source_id"]], policy["sources"][row["source_id"]])

    def admission_unit(self, standalone, drift):
        domain, record = self.record()
        with contextlib.ExitStack() as stack:
            stack.enter_context(patch.object(windows, "host_os", return_value="windows"))
            snapshots = stack.enter_context(patch.object(windows, "admission", side_effect=["before", "after" if drift else "before"]))
            stack.enter_context(patch.object(windows, "build_inventory", return_value=self.inventory))
            stack.enter_context(patch.object(windows, "read_json", return_value=self.policy))
            stack.enter_context(patch.object(normal, "discover", return_value=self.cases))
            stack.enter_context(patch.object(windows, "split", return_value=(domain, None, None, None)))
            if standalone:
                stack.enter_context(patch.object(sys, "argv", ["windows_ntfs_unit.py"]))
                stack.enter_context(patch.object(windows.tempfile, "mkdtemp", return_value=str(ROOT)))
                stack.enter_context(patch.object(windows, "run_domain", return_value=record))
                invoke = windows.main
            else:
                stack.enter_context(patch.object(normal, "run_selected", return_value=record))
                invoke = lambda: windows.child(ROOT, ROOT / "unused.json")
            if drift:
                with self.assertRaisesRegex(InventoryError, "source drift"):
                    invoke()
            else:
                invoke()
            self.assertEqual(snapshots.call_args_list, [unittest.mock.call(ROOT), unittest.mock.call(ROOT)])

    def test_child_admission_before_after_contract_pure_unit(self):
        for drift in (False, True):
            with self.subTest(drift=drift):
                self.admission_unit(False, drift)

    def test_standalone_admission_before_after_contract_pure_unit(self):
        for drift in (False, True):
            with self.subTest(drift=drift):
                self.admission_unit(True, drift)

    def test_normal_main_splits_then_runs_the_windows_domain_before_dispatch(self):
        initial, policy, suite = object(), object(), unittest.TestSuite()
        tracked_inventory, tracked_policy, tracked_suite = object(), object(), unittest.TestSuite()
        relevant_inventory, relevant_policy, relevant_suite = object(), object(), unittest.TestSuite()
        builder_inventory, builder_policy, builder_suite = object(), object(), unittest.TestSuite()
        cleanup_inventory, cleanup_policy, cleanup_suite = object(), object(), unittest.TestSuite()
        ntfs_inventory, ntfs_policy, ntfs_suite = object(), object(), unittest.TestSuite()
        ntfs_plan = dict(host_os="macos", required_pairs=[[windows.SOURCE_ID, "windows"]],
                         selected=[], not_required=[windows.SOURCE_ID], new_suite=unittest.TestSuite())
        normal_plan = dict(host_os="macos", required_pairs=[], selected=[], not_required=[],
                           old_suite=unittest.TestSuite())
        child_record = dict(host_os="macos", required_pairs=[], selected=[], not_required=[],
                            completed_pairs=[], success=True, skips=0, tests_run=0)
        with tempfile.TemporaryDirectory() as directory:
            with contextlib.ExitStack() as stack:
                stack.enter_context(patch.object(normal, "host_os", return_value="macos"))
                stack.enter_context(patch.object(normal, "admission", side_effect=["before", "before"]))
                stack.enter_context(patch.object(normal, "build_inventory", return_value=initial))
                stack.enter_context(patch.object(normal, "read_json", return_value=policy))
                stack.enter_context(patch.object(normal, "discover", return_value=suite))
                stack.enter_context(patch("runner_platform.tracked_link_unit.split", return_value=(object(), tracked_inventory, tracked_policy, tracked_suite)))
                stack.enter_context(patch("runner_platform.relevant_git_unit.split", return_value=({}, relevant_inventory, relevant_policy, relevant_suite)))
                stack.enter_context(patch("runner_platform.relevant_git_unit._split_builder", return_value=(dict(new_suite=unittest.TestSuite()), builder_inventory, builder_policy, builder_suite)))
                stack.enter_context(patch("runner_platform.storybook_cleanup_unit.split", return_value=(object(), cleanup_inventory, cleanup_policy, cleanup_suite)))
                split_domain = stack.enter_context(patch.object(windows, "split", return_value=(ntfs_plan, ntfs_inventory, ntfs_policy, ntfs_suite)))
                run_domain = stack.enter_context(patch.object(windows, "run_domain"))
                dispatch = stack.enter_context(patch.object(normal, "dispatch", return_value=normal_plan))
                stack.enter_context(patch.object(normal, "run_selected"))
                stack.enter_context(patch.object(normal, "launch_resolver", return_value=child_record))
                stack.enter_context(patch.object(normal, "verify_completed"))
                stack.enter_context(patch("runner_platform.storybook_cleanup_unit.run_domain"))
                stack.enter_context(patch("runner_platform.relevant_git_unit.launch", return_value={}))
                stack.enter_context(patch("runner_platform.relevant_git_unit.verify_record"))
                stack.enter_context(patch("runner_platform.tracked_link_unit.run_domain"))
                stack.enter_context(patch.object(normal.tempfile, "mkdtemp", return_value=directory))
                stack.enter_context(patch.object(sys, "argv", ["normal_unit.py"]))
                self.assertEqual(normal.main(), 0)
                split_domain.assert_called_once_with(cleanup_inventory, cleanup_policy, cleanup_suite, ROOT, "macos")
                dispatch.assert_called_once_with(ntfs_inventory, ntfs_policy, ntfs_suite, ROOT, "macos")
                run_domain.assert_called_once()
                self.assertEqual(run_domain.call_args.args[0], ROOT)
                self.assertEqual(run_domain.call_args.args[2:], ("macos", ntfs_plan))


if __name__ == "__main__":
    unittest.main()
