import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path


class ReleaseBranchVersionTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        scripts = self.root / "scripts/release"
        scripts.mkdir(parents=True)
        for name in ("resolve-release-version.sh", "verify-version.sh"):
            shutil.copy2(Path(__file__).resolve().parents[1] / "release" / name, scripts)

    def resolve(self, branch, version="0.1.0"):
        (self.root / "Cargo.toml").write_text(f'[workspace.package]\nversion = "{version}"\n')
        return subprocess.run(
            ["bash", "scripts/release/resolve-release-version.sh", "pull_request", "v0.1.0", branch],
            cwd=self.root, env={**os.environ, "GITHUB_OUTPUT": ""},
            capture_output=True, text=True,
        )

    def test_first_candidate_and_normal_branch_emit_the_same_version(self):
        for branch in ("release/v0.1.0", "release/v0.1.0-candidate"):
            with self.subTest(branch=branch):
                result = self.resolve(branch)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stdout, "version=v0.1.0\nversion_bare=0.1.0\n")

    def test_candidate_never_overrides_manifest_or_other_release_names(self):
        self.assertNotEqual(self.resolve("release/v0.1.0-candidate", "0.1.1").returncode, 0)
        self.assertEqual(self.resolve("release/v0.1.1", "0.1.1").returncode, 0)
        self.assertNotEqual(self.resolve("release/v0.1.1-candidate", "0.1.1").returncode, 0)
        for branch in ("release/v0.1.0-candidate-2", "release/v0.1.0-rc", "v0.1.0-candidate"):
            with self.subTest(branch=branch):
                self.assertNotEqual(self.resolve(branch).returncode, 0)
