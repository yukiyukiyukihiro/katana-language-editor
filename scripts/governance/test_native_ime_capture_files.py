"""Filesystem contract tests for native IME capture assembly."""

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "testing"))

from native_ime_capture_files import assemble


APP_FILES = ("window-observation.json", "native-frame.png", "native-frame.manifest.json")
DRIVER_FILES = (
    "os-transcript.json",
    "native-ime-evidence-artifact.json",
    "native-ime-verification-expectations.json",
)
IDENTITY = {"platform": "macos", "checkout_sha": "a" * 40, "run_id": "9001", "attempt": "2"}
PID = 4172
CHALLENGE = "c" * 64


def encoded(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()


def fixture(root, identity=IDENTITY, pid=PID, challenge=CHALLENGE):
    app = root / "app"
    driver = root / "driver"
    app.mkdir()
    driver.mkdir()
    window = {
        "schema": "kle-native-window-observation-v1",
        "platform": identity["platform"],
        "process_id": pid,
        "launch_challenge": challenge,
    }
    transcript = {
        **identity,
        "observed_app_pid": pid,
        "launch_challenge": challenge,
        "input_origins": ["os-native"],
    }
    files = {
        "window-observation.json": encoded(window),
        "native-frame.png": b"fixture-png-bytes",
        "native-frame.manifest.json": encoded({"png_path": "native-frame.png"}),
        "os-transcript.json": encoded(transcript),
        "native-ime-evidence-artifact.json": b"artifact-bytes",
        "native-ime-verification-expectations.json": b"expectation-bytes",
    }
    for name in APP_FILES:
        (app / name).write_bytes(files[name])
    for name in DRIVER_FILES:
        (driver / name).write_bytes(files[name])
    return app, driver, files


class NativeImeCaptureFilesTests(unittest.TestCase):
    def test_combines_exact_files_and_preserves_bytes(self):
        with tempfile.TemporaryDirectory() as raw:
            app, driver, expected = fixture(Path(raw))
            output = Path(raw) / "capture"
            assemble(app, driver, output, identity=IDENTITY, pid=PID, challenge=CHALLENGE)
            self.assertEqual({path.name for path in output.iterdir()}, set(APP_FILES + DRIVER_FILES))
            actual = {path.name: path.read_bytes() for path in output.iterdir()}
            self.assertEqual(actual, expected)

    def test_rejects_wrong_pid_challenge_candidate_or_attempt(self):
        cases = (("pid", {"process_id": PID + 1}), ("challenge", {"launch_challenge": "d" * 64}),
                 ("candidate", {"platform": "linux"}), ("attempt", {"attempt": "3"}))
        for label, change in cases:
            with self.subTest(label=label), tempfile.TemporaryDirectory() as raw:
                root = Path(raw)
                app, driver, _ = fixture(root)
                target = (app / "window-observation.json"
                          if label in {"pid", "challenge", "candidate"}
                          else driver / "os-transcript.json")
                value = json.loads(target.read_text())
                value.update(change)
                target.write_bytes(encoded(value))
                with self.assertRaises(ValueError):
                    assemble(app, driver, root / "capture.zip", identity=IDENTITY,
                             pid=PID, challenge=CHALLENGE)

    def test_driver_cannot_add_or_replace_app_files(self):
        for name in ("native-frame.png", "window-observation.json"):
            with self.subTest(name=name), tempfile.TemporaryDirectory() as raw:
                root = Path(raw)
                app, driver, _ = fixture(root)
                (driver / name).write_bytes(b"driver-owned")
                with self.assertRaises(ValueError):
                    assemble(app, driver, root / "capture.zip", identity=IDENTITY,
                             pid=PID, challenge=CHALLENGE)

    def test_rejects_symlink_or_root_alias(self):
        with tempfile.TemporaryDirectory() as raw:
            root = Path(raw)
            app, driver, _ = fixture(root)
            link = root / "app-link"
            link.symlink_to(app, target_is_directory=True)
            with self.assertRaises(ValueError):
                assemble(link, driver, root / "link.zip", identity=IDENTITY,
                         pid=PID, challenge=CHALLENGE)
            with self.assertRaises(ValueError):
                assemble(app, app, root / "alias.zip", identity=IDENTITY,
                         pid=PID, challenge=CHALLENGE)

    def test_rejects_existing_output(self):
        with tempfile.TemporaryDirectory() as raw:
            root = Path(raw)
            app, driver, _ = fixture(root)
            output = root / "capture.zip"
            output.write_bytes(b"do-not-replace")
            with self.assertRaises(ValueError):
                assemble(app, driver, output, identity=IDENTITY, pid=PID, challenge=CHALLENGE)


if __name__ == "__main__":
    unittest.main()
