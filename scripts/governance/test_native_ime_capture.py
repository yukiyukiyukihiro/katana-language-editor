"""Unit checks for runner admission, driver pinning, and direct process reaping."""

import hashlib
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "testing"))

from native_ime_capture import _reap, _wait_success, qualified_identity, snapshot_driver


CHECKOUT = "a" * 40
ENVIRONMENT = dict(GITHUB_ACTIONS="true", GITHUB_REPOSITORY="HiroyukiFuruno/katana-language-editor",
                   GITHUB_SHA=CHECKOUT, RUNNER_ENVIRONMENT="self-hosted", RUNNER_OS="Linux",
                   GITHUB_RUN_ID="123", GITHUB_RUN_ATTEMPT="2")


class NativeImeCaptureTests(unittest.TestCase):
    def test_admits_only_the_expected_real_runner_context(self):
        identity = qualified_identity(ENVIRONMENT, "Linux", CHECKOUT)
        self.assertEqual(identity, dict(platform="linux", checkout_sha=CHECKOUT,
                                        run_id="123", attempt="2"))
        for patch in (dict(GITHUB_ACTIONS="false"), dict(RUNNER_ENVIRONMENT="github-hosted"),
                      dict(GITHUB_SHA="b" * 40), dict(GITHUB_REPOSITORY="other/repo"),
                      dict(RUNNER_OS="macOS"), dict(GITHUB_RUN_ATTEMPT="02")):
            with self.subTest(patch=patch), self.assertRaises(ValueError):
                qualified_identity({**ENVIRONMENT, **patch}, "Linux", CHECKOUT)

    def test_snapshot_only_returns_the_digest_bound_driver_bytes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            original = root / "driver"
            original.write_bytes(b"approved bytes")
            expected = hashlib.sha256(original.read_bytes()).hexdigest()
            snapshot = snapshot_driver(original, expected, root / "snapshot")
            original.write_bytes(b"replacement bytes")
            self.assertEqual(snapshot.read_bytes(), b"approved bytes")
            with self.assertRaisesRegex(ValueError, "driver digest mismatch"):
                snapshot_driver(original, expected, root / "mismatched")

    def test_failed_or_timed_out_direct_children_are_waited(self):
        failed = subprocess.Popen([sys.executable, "-c", "raise SystemExit(3)"])
        try:
            with self.assertRaisesRegex(ValueError, "did not exit successfully"):
                _wait_success(failed, time.monotonic() + 5, "driver")
        finally:
            _reap(failed)
        self.assertEqual(failed.returncode, 3)

        sleeping = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(60)"])
        try:
            with self.assertRaises(subprocess.TimeoutExpired):
                _wait_success(sleeping, time.monotonic() + 0.1, "Storybook")
        finally:
            _reap(sleeping)
        self.assertIsNotNone(sleeping.returncode)
        self.assertNotEqual(sleeping.returncode, 0)


if __name__ == "__main__":
    unittest.main()
