import os
import shutil
import subprocess
import unittest
from pathlib import Path


REPO_ROOT = Path(__file__).resolve().parents[2]
JUSTFILE = REPO_ROOT / "Justfile"


class JustEntrypointTests(unittest.TestCase):
    def test_update_dry_run_does_not_require_katana_repo(self):
        just = shutil.which("just")
        self.assertIsNotNone(just, "just must be installed; this test must not skip")

        environment = os.environ.copy()
        environment.pop("KATANA_REPO", None)
        environment["RTK"] = ""
        result = subprocess.run(
            [just, "--justfile", str(JUSTFILE), "--dry-run", "update"],
            cwd=REPO_ROOT,
            env=environment,
            capture_output=True,
            text=True,
            check=False,
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(result.stdout, "")
        self.assertEqual(
            result.stderr.splitlines(),
            ["cargo upgrade --compatible allow --incompatible ignore", "cargo update"],
        )


if __name__ == "__main__":
    unittest.main()
