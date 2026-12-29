import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from tab_group_media_evidence_cases import _TabGroupMediaEvidenceCases
from tab_group_media_evidence_just_case import _TabGroupMediaEvidenceJustRecipeCase


class TabGroupMediaEvidenceTests(_TabGroupMediaEvidenceCases, _TabGroupMediaEvidenceJustRecipeCase, unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve()

    def run_helper(self, collapse: Path, expansion: Path, clear_active: Path, outside_active: Path, transfer: Path | None = None, ungroup: Path | None = None) -> subprocess.CompletedProcess[str]:
        if transfer is None:
            transfer = self.root / "transfer"
        if ungroup is None:
            ungroup = self.root / "ungroup"
        helper = Path(__file__).resolve().parents[1] / "testing/prepare_tab_group_media_evidence.py"
        return subprocess.run(
            [sys.executable, "-B", str(helper), "--collapse-dir", str(collapse), "--expansion-dir", str(expansion),
             "--clear-active-dir", str(clear_active), "--outside-active-dir", str(outside_active),
             "--transfer-dir", str(transfer), "--ungroup-dir", str(ungroup)],
            cwd=Path(__file__).resolve().parents[2], capture_output=True, text=True, check=False,
            encoding="utf-8", timeout=10,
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


del _TabGroupMediaEvidenceCases, _TabGroupMediaEvidenceJustRecipeCase


if __name__ == "__main__":
    unittest.main()
