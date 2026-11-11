import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
HELPER = ROOT / "scripts/testing/prepare_tab_group_media_evidence.py"


class TabGroupMediaEvidenceTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve()

    def run_helper(self, collapse: Path, expansion: Path, clear_active: Path, outside_active: Path) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [sys.executable, "-B", str(HELPER), "--collapse-dir", str(collapse),
             "--expansion-dir", str(expansion), "--clear-active-dir", str(clear_active),
             "--outside-active-dir", str(outside_active)],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
            encoding="utf-8",
            timeout=10,
            env={**os.environ, "PYTHONDONTWRITEBYTECODE": "1", "PYTHONUTF8": "1"},
        )

    def expected_path(self, path: Path) -> str:
        value = str(path)
        if os.name != "nt":
            return value
        if value.startswith("\\\\"):
            return "\\\\?\\UNC\\" + value.lstrip("\\")
        return "\\\\?\\" + value

    def assert_rejected_without_creation(self, collapse: Path, expansion: Path, clear_active: Path, outside_active: Path, absent: Path):
        result = self.run_helper(collapse, expansion, clear_active, outside_active)
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertFalse(absent.exists(), f"validation created {absent}")

    def test_rejects_collapse_parent_of_expansion_without_creating_parent(self):
        parent = self.root / "collapse"
        self.assert_rejected_without_creation(parent, parent / "expansion", self.root / "clear", self.root / "outside", parent)

    def test_rejects_expansion_parent_of_collapse_without_creating_parent(self):
        parent = self.root / "expansion"
        self.assert_rejected_without_creation(parent / "collapse", parent, self.root / "clear", self.root / "outside", parent)

    def test_accepts_sibling_destinations(self):
        collapse = self.root / "evidence" / "collapse"
        expansion = self.root / "evidence" / "expansion"
        clear_active = self.root / "evidence" / "clear-active"
        outside_active = self.root / "evidence" / "outside-active"
        result = self.run_helper(collapse, expansion, clear_active, outside_active)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(
            result.stdout.splitlines(),
            [self.expected_path(collapse), self.expected_path(expansion), self.expected_path(clear_active), self.expected_path(outside_active)],
        )
        self.assertTrue(collapse.parent.is_dir())
        self.assertTrue(expansion.parent.is_dir())
        self.assertFalse(collapse.exists())
        self.assertFalse(expansion.exists())
        self.assertFalse(clear_active.exists())
        self.assertFalse(outside_active.exists())

    def test_cli_emits_exactly_four_utf8_lf_lines_without_cr(self):
        paths = (
            self.root / "証跡" / "collapse",
            self.root / "証跡" / "expansion",
            self.root / "証跡" / "clear-active",
            self.root / "証跡" / "outside-active",
        )
        result = subprocess.run(
            [sys.executable, "-B", str(HELPER), "--collapse-dir", str(paths[0]),
             "--expansion-dir", str(paths[1]), "--clear-active-dir", str(paths[2]),
             "--outside-active-dir", str(paths[3])],
            cwd=ROOT,
            capture_output=True,
            check=False,
            timeout=10,
            env={**os.environ, "PYTHONDONTWRITEBYTECODE": "1", "PYTHONUTF8": "1"},
        )
        self.assertEqual(result.returncode, 0, result.stderr.decode("utf-8", errors="replace"))
        expected = ("\n".join(self.expected_path(path) for path in paths) + "\n").encode("utf-8")
        self.assertEqual(result.stdout, expected)
        self.assertEqual(result.stdout.count(b"\n"), 4)
        self.assertNotIn(b"\r", result.stdout)

    @unittest.skipIf(os.name == "nt", "POSIX permits newline characters in filenames")
    def test_rejects_newline_in_path_before_creating_any_parent(self):
        first_parent = self.root / "must-not-be-created"
        newline_path = self.root / "invalid\nparent" / "expansion"
        result = self.run_helper(first_parent / "collapse", newline_path, self.root / "clear", self.root / "outside")
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertFalse(first_parent.exists())
        self.assertFalse(newline_path.parent.exists())

    @unittest.skipIf(os.name != "posix", "POSIX can pass undecodable bytes in argv")
    def test_rejects_non_utf8_path_before_creating_any_parent(self):
        first_parent = self.root / "must-not-be-created"
        invalid = self.root / ("invalid-" + os.fsdecode(b"\xff")) / "expansion"
        result = self.run_helper(first_parent / "collapse", invalid, self.root / "clear", self.root / "outside")
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("not representable as UTF-8", result.stderr)
        self.assertFalse(first_parent.exists())

    def test_existing_second_destination_fails_before_first_parent_creation(self):
        existing = self.root / "already-there"
        existing.mkdir()
        first_parent = self.root / "must-not-be-created"
        result = self.run_helper(first_parent / "collapse", existing, self.root / "clear", self.root / "outside")
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertFalse(first_parent.exists())
        self.assertTrue(existing.is_dir())

    def test_symlinked_second_parent_fails_before_first_parent_creation(self):
        target = self.root / "real-parent"
        target.mkdir()
        link = self.root / "linked-parent"
        try:
            link.symlink_to(target, target_is_directory=True)
        except (NotImplementedError, OSError) as error:
            self.skipTest(f"directory symlink creation unavailable: {error}")
        first_parent = self.root / "must-not-be-created"
        result = self.run_helper(first_parent / "collapse", link / "expansion", self.root / "clear", self.root / "outside")
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertFalse(first_parent.exists())
        self.assertTrue(link.is_symlink())

    def test_invalid_third_destination_leaves_first_two_parents_untouched(self):
        first_parent = self.root / "must-not-be-created-first"
        second_parent = self.root / "must-not-be-created-second"
        existing = self.root / "already-there-third"
        existing.mkdir()
        result = self.run_helper(first_parent / "collapse", second_parent / "expansion", existing, self.root / "outside")
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertFalse(first_parent.exists())
        self.assertFalse(second_parent.exists())
        self.assertTrue(existing.is_dir())

    def test_just_recipe_rejects_nested_fourth_destination_during_preparation(self):
        first_parent = self.root / "must-not-be-created-first"
        second_parent = self.root / "must-not-be-created-second"
        second_destination = second_parent / "expansion"
        third_parent = self.root / "must-not-be-created-third"
        cargo_home = self.root / "cargo-home"
        cargo_target = self.root / "cargo-target"
        env = {
            **os.environ,
            "CARGO_NET_OFFLINE": "true",
            "CARGO_HOME": str(cargo_home),
            "CARGO_TARGET_DIR": str(cargo_target),
            "KLE_TAB_GROUP_EVIDENCE_DIR": str(first_parent / "collapse"),
            "KLE_TAB_GROUP_EXPANSION_EVIDENCE_DIR": str(second_destination),
            "KLE_TAB_GROUP_CLEAR_ACTIVE_EVIDENCE_DIR": str(third_parent / "clear-active"),
            "KLE_TAB_GROUP_OUTSIDE_ACTIVE_EVIDENCE_DIR": str(second_destination / "outside-active"),
        }
        result = subprocess.run(
            ["just", "--justfile", str(ROOT / "Justfile"), "tab-group-media-evidence"],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
            encoding="utf-8",
            timeout=10,
            env=env,
        )

        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertEqual(result.stdout, "")
        self.assertGreaterEqual(len(result.stderr.splitlines()), 2)
        self.assertEqual(
            result.stderr.splitlines()[:2],
            [
                "tab-group media evidence directories must be separate",
                "Failed to prepare tab-group media evidence directories.",
            ],
        )
        self.assertFalse(first_parent.exists())
        self.assertFalse(second_parent.exists())
        self.assertFalse(third_parent.exists())
        self.assertFalse(cargo_home.exists())
        self.assertFalse(cargo_target.exists())


if __name__ == "__main__":
    unittest.main()
