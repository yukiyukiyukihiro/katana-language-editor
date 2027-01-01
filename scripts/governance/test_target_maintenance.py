"""実プロセスと実 Cargo で隔離検査と掃除の排他を確認する。"""

from pathlib import Path
import os
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
RUNNER = Path("scripts/testing/isolated-linux")
HOLD_RUNNER = r"""
set -euo pipefail
source scripts/testing/isolated-linux/owned-phase.sh
initialize_owned_state "$(target_lock_dir)"
trap release_runner_resources EXIT
initialize_owned_ipc
acquire_runner_lock
printf 'runner-held\n'
IFS= read -r ignored
"""
HOLD_MAINTENANCE = r"""
if [[ "$1" == sweep ]]; then
    printf 'maintenance-held\n'
    IFS= read -r ignored
fi
exec cargo "$@"
"""


class TargetMaintenanceTests(unittest.TestCase):
    def setUp(self):
        fixture = tempfile.TemporaryDirectory()
        self.addCleanup(fixture.cleanup)
        self.root = Path(fixture.name)
        self.target = self.root / "target"
        self.env = os.environ | {
            "CARGO": "cargo",
            "CARGO_TARGET_DIR": str(self.target),
            "CARGO_BUILD_BUILD_DIR": str(self.target),
        }
        self.run_command("git", "init", "--quiet").check_returncode()
        shutil.copy2(ROOT / "Justfile", self.root / "Justfile")
        shutil.copytree(ROOT / "scripts/recipes", self.root / "scripts/recipes")
        shutil.copytree(ROOT / RUNNER, self.root / RUNNER)
        (self.root / "Cargo.toml").write_text(
            '[package]\nname = "clean-test"\nversion = "0.1.0"\nedition = "2024"\n[workspace]\n',
            encoding="utf-8",
        )
        (self.root / "src").mkdir()
        (self.root / "src/lib.rs").write_text("", encoding="utf-8")
        self.target.mkdir()
        self.artifact = self.target / "sentinel"
        self.artifact.write_text("in use", encoding="utf-8")
        self.lock = self.root / ".git/kle-isolated-linux.lock"

    def run_command(self, *command, input_text=None):
        return subprocess.run(
            command, cwd=self.root, env=self.env, capture_output=True,
            text=True, input=input_text, timeout=20
        )

    def start_owner(self, *command):
        return subprocess.Popen(
            command, cwd=self.root, env=self.env,
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True
        )

    def test_active_runner_blocks_both_clean_recipes(self):
        with self.start_owner("bash", "-c", HOLD_RUNNER) as owner:
            try:
                self.assertEqual(owner.stdout.readline().strip(), "runner-held")
                for recipe in ("clean", "sweep"):
                    refused = self.run_command("just", "--color", "never", recipe)
                    self.assertEqual(refused.returncode, 75, refused.stderr)
                    self.assertIn("target lease is held", refused.stderr)
                    self.assertEqual(self.artifact.read_text(encoding="utf-8"), "in use")
                    self.assertTrue(self.lock.is_dir())
            finally:
                owner.communicate("\n", timeout=20)
            self.assertEqual(owner.returncode, 0)

        self.run_command("just", "clean").check_returncode()
        self.assertFalse(self.artifact.exists())
        self.assertFalse(self.lock.exists())

    def test_maintenance_blocks_a_concurrent_runner(self):
        with self.start_owner(
            "bash", str(RUNNER / "target-maintenance.sh"), "clean",
            "bash", "-c", HOLD_MAINTENANCE, "cargo",
        ) as cleaner:
            try:
                self.assertEqual(cleaner.stdout.readline().strip(), "maintenance-held")
                refused = self.run_command("bash", "-c", HOLD_RUNNER, input_text="\n")
                self.assertNotEqual(refused.returncode, 0, refused.stdout)
                self.assertNotIn("runner-held", refused.stdout)
                self.assertTrue(self.lock.is_dir())
                self.assertTrue(self.artifact.is_file())
            finally:
                cleaner.communicate("\n", timeout=20)
            self.assertEqual(cleaner.returncode, 0)
        self.assertFalse(self.artifact.exists())
        self.assertFalse(self.lock.exists())
