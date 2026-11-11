"""Parser regression cases and a real, unmocked current-process observation."""

import importlib.util
import os
import unittest
from pathlib import Path


MODULE_PATH = Path(__file__).with_name("process_inventory.py")
SPEC = importlib.util.spec_from_file_location("process_inventory", MODULE_PATH)
INVENTORY = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(INVENTORY)


class ProcessInventoryParserTests(unittest.TestCase):
    def test_posix_name_and_spaces_are_read_from_ucomm(self):
        rows = INVENTORY.parse_posix_output("4321 rust-analyzer\n4322 app with spaces\n")
        self.assertEqual(rows, [{"pid": 4321, "name": "rust-analyzer"},
                                {"pid": 4322, "name": "app with spaces"}])

    def test_posix_invalid_and_duplicate_pid_fail(self):
        for output in ("not-a-pid rusttool\n", "-1 rusttool\n", "77 rusttool\n77 cargo\n"):
            with self.subTest(output=output), self.assertRaises(ValueError):
                INVENTORY.parse_posix_output(output)
        self.assertEqual(INVENTORY.parse_posix_output("0 kernel_task\n"),
                         [{"pid": 0, "name": "kernel_task"}])

    def test_windows_headerless_csv_is_structurally_parsed(self):
        output = '"RustTool.EXE","81","Console","1","1,024 K"\r\n'
        self.assertEqual(INVENTORY.parse_windows_output(output),
                         [{"pid": 81, "name": "RustTool.EXE"}])
        rows = INVENTORY.parse_windows_output(output)
        self.assertEqual(INVENTORY.filter_processes(rows, ["rusttool"], [], True), rows)

    def test_windows_invalid_and_duplicate_rows_fail(self):
        for output in (
            '"app.exe","x","Console","1","1 K"\r\n',
            '"app.exe","-1","Console","1","1 K"\r\n',
            '"app.exe","2","Console"\r\n',
            '"app.exe","2","Console","1","1 K"\r\n'
            '"other.exe","2","Console","1","1 K"\r\n',
        ):
            with self.subTest(output=output), self.assertRaises(ValueError):
                INVENTORY.parse_windows_output(output)
        self.assertEqual(INVENTORY.parse_windows_output(
            '"System Idle Process","0","Services","0","8 K"\r\n'),
            [{"pid": 0, "name": "System Idle Process"}])

    def test_non_windows_scope_comparison_preserves_case(self):
        rows = [{"pid": 5, "name": "RustTool"}]
        self.assertEqual(INVENTORY.filter_processes(rows, ["rusttool"], [], False), [])
        self.assertEqual(INVENTORY.filter_processes(rows, ["RustTool"], [], False), rows)

    def test_scope_rejects_empty_paths_and_posix_names_over_ucomm_limit(self):
        for exact, prefixes in (([], []), (["  "], []), (["/opt/rustc"], []),
                                ([], ["rusttool\\bin"]), (["1234567890123456"], [])):
            with self.subTest(exact=exact, prefixes=prefixes), self.assertRaises(ValueError):
                INVENTORY.validate_scope(exact, prefixes, False)
        INVENTORY.validate_scope(["rustc"], ["rust-"], False)
        INVENTORY.validate_scope(["a" * 100], [], True)


class ProcessInventoryLiveTests(unittest.TestCase):
    def test_collector_includes_this_python_pid(self):
        rows = INVENTORY.collect_processes()
        self.assertTrue(all(isinstance(row["pid"], int) and row["name"]
                            for row in rows))
        self.assertIn(os.getpid(), {row["pid"] for row in rows})


if __name__ == "__main__":
    unittest.main()
