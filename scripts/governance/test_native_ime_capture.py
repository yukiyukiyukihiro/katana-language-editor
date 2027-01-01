"""Unit checks for runner admission, driver pinning, and direct process reaping."""

import hashlib
import os
import subprocess
import sys
import tempfile
import time
import tomllib
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "testing"))

from native_ime_capture import (_reap, _wait_capture_success, qualified_identity,
                                snapshot_driver, validate_driver)


CHECKOUT = "a" * 40
ENVIRONMENT = dict(GITHUB_ACTIONS="true", GITHUB_REPOSITORY="yukiyukiyukihiro/katana-language-editor",
                   GITHUB_SHA=CHECKOUT, RUNNER_ENVIRONMENT="self-hosted", RUNNER_OS="Linux",
                   GITHUB_RUN_ID="123", GITHUB_RUN_ATTEMPT="2")


class NativeImeCaptureTests(unittest.TestCase):
    def test_admits_only_the_expected_real_runner_context(self):
        manifest = Path(__file__).resolve().parents[2] / "Cargo.toml"
        package = tomllib.loads(manifest.read_text(encoding="utf-8"))["workspace"]["package"]
        self.assertEqual(package["repository"], "https://github.com/" + ENVIRONMENT["GITHUB_REPOSITORY"])
        identity = qualified_identity(ENVIRONMENT, "Linux", CHECKOUT)
        self.assertEqual(identity, dict(platform="linux", checkout_sha=CHECKOUT,
                                        run_id="123", attempt="2"))
        for patch in (dict(GITHUB_ACTIONS="false"), dict(RUNNER_ENVIRONMENT="github-hosted"),
                      dict(GITHUB_REPOSITORY="HiroyukiFuruno/katana-language-editor"),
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

    def test_check_driver_accepts_only_the_canonical_deployed_file(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            driver = root / "driver"
            driver.write_bytes(b"approved bytes")
            digest = hashlib.sha256(driver.read_bytes()).hexdigest()
            validate_driver(driver, digest)
            self.assertEqual(list(root.iterdir()), [driver])
            replacement = root / "replacement"
            replacement.write_bytes(b"replacement bytes")
            driver.unlink()
            driver.symlink_to(replacement)
            with self.assertRaisesRegex(ValueError, "canonical absolute path"):
                validate_driver(driver, digest)

    def test_check_driver_rejects_a_replaced_deployed_file(self):
        with tempfile.TemporaryDirectory() as directory:
            driver = Path(directory).resolve() / "driver"
            driver.write_bytes(b"approved bytes")
            digest = hashlib.sha256(driver.read_bytes()).hexdigest()
            driver.write_bytes(b"replacement bytes")
            with self.assertRaisesRegex(ValueError, "digest mismatch"):
                validate_driver(driver, digest)

    def test_check_only_cli_rejects_local_identity_and_conflicting_options(self):
        script = Path(__file__).resolve().parents[1] / "testing/native_ime_capture.py"
        command = [sys.executable, "-B", str(script), "--check-driver"]
        for arguments, expected in (([], "requires the dedicated GitHub host"),
                                    (["--app", "unused"], "incompatible")):
            with self.subTest(arguments=arguments):
                result = subprocess.run(command + arguments, env={**os.environ, "GITHUB_ACTIONS": "false"},
                                        capture_output=True, text=True, timeout=10)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(expected, result.stderr)

    def test_failed_or_timed_out_direct_children_are_waited(self):
        failed = subprocess.Popen([sys.executable, "-c", "raise SystemExit(3)"])
        try:
            with self.assertRaisesRegex(ValueError, "did not exit successfully"):
                _wait_capture_success(((failed, "driver"),), time.monotonic() + 5)
        finally:
            _reap(failed)
        self.assertEqual(failed.returncode, 3)

        sleeping = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(60)"])
        try:
            with self.assertRaises(TimeoutError):
                _wait_capture_success(((sleeping, "Storybook"),), time.monotonic() + 0.1)
        finally:
            _reap(sleeping)
        self.assertIsNotNone(sleeping.returncode)
        self.assertNotEqual(sleeping.returncode, 0)

    def test_storybook_failure_is_reported_while_driver_is_still_waiting(self):
        driver = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(60)"])
        storybook = None
        try:
            storybook = subprocess.Popen([sys.executable, "-c", "raise SystemExit(7)"])
            with self.assertRaisesRegex(ValueError, "Storybook did not exit successfully"):
                _wait_capture_success(((driver, "driver"), (storybook, "Storybook")),
                                      time.monotonic() + 5)
            self.assertIsNone(driver.poll())
        finally:
            try:
                _reap(driver)
            finally:
                _reap(storybook)
        self.assertEqual(storybook.returncode, 7)
        self.assertIsNotNone(driver.returncode)

    def test_clean_children_succeed_in_either_inspection_order(self):
        for inspection_order in (False, True):
            with self.subTest(inspection_order=inspection_order):
                driver = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(0.05)"])
                storybook = None
                try:
                    storybook = subprocess.Popen([sys.executable, "-c", "raise SystemExit(0)"])
                    children = ((driver, "driver"), (storybook, "Storybook"))
                    if inspection_order:
                        children = children[::-1]
                    _wait_capture_success(children, time.monotonic() + 5)
                finally:
                    try:
                        _reap(driver)
                    finally:
                        _reap(storybook)
                self.assertEqual(driver.returncode, 0)
                self.assertEqual(storybook.returncode, 0)


if __name__ == "__main__":
    unittest.main()
