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
from ntfs_domain_fixture import NtfsDomainFixture, ROOT, assignment, fixture


class NtfsExecution(NtfsDomainFixture):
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

    def assert_child_output_separation_preserves_following_resolver_pure_unit(self):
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

    def assert_child_output_reuse_fails_closed_and_preserves_evidence_pure_unit(self):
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

    def assert_real_discovery_split_preserves_ast_objects_and_order_without_running_bodies(self):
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

    def assert_normal_main_splits_then_runs_the_windows_domain_before_dispatch(self):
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
