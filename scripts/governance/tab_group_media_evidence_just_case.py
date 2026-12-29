import os
import subprocess
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class _TabGroupMediaEvidenceJustRecipeCase:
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
            "KLE_TAB_GROUP_TRANSFER_EVIDENCE_DIR": str(self.root / "transfer"),
            "KLE_TAB_GROUP_UNGROUP_EVIDENCE_DIR": str(self.root / "ungroup"),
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
