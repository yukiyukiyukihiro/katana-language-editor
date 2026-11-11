"""Real launcher rejection on unsupported macOS; no mocks or build tools."""

import importlib.util
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


DIRECTORY = Path(__file__).resolve().parent / "isolated-linux"
LAUNCHER = DIRECTORY / "owned_process.py"
SPEC = importlib.util.spec_from_file_location("owned_platform_ipc", DIRECTORY / "owned_process_ipc.py")
IPC = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(IPC)


class NativeOwnershipPlatformTests(unittest.TestCase):
    def test_native_backend_is_verified_or_rejects_before_command(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            ipc = root / "ipc"
            ipc.mkdir(mode=0o700)
            token = IPC.create(ipc)
            phase = "1"
            IPC.prepare(ipc, phase)
            marker = root / "must-not-run"
            command = [sys.executable, "-B", "-c",
                       "from pathlib import Path; import sys; Path(sys.argv[1]).touch()",
                       str(marker)]

            result = subprocess.run(
                [sys.executable, "-B", str(LAUNCHER), "run", str(ipc), token,
                 phase, "validate", "--", *command],
                capture_output=True, text=True, timeout=20,
            )

            record = IPC.read(ipc / phase / "result.json")
            if sys.platform != "darwin":
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertTrue(marker.exists())
                self.assertIs(record["cleanup_complete"], True)
                self.assertIs(record["direct_child_waited"], True)
                self.assertEqual(record["errors"], [])
                IPC.check(ipc, phase)
                return

            self.assertEqual(result.returncode, 125, result.stdout + result.stderr)
            self.assertFalse(marker.exists())
            self.assertIs(record["cleanup_complete"], False)
            self.assertEqual(record["registration"], "pending")
            self.assertIsNone(record["returncode"])
            self.assertNotIn("identity", record)
            self.assertNotIn("command_pid", record)
            self.assertFalse((ipc / phase / "identity.json").exists())
            error = ("unsupported POSIX ownership backend: darwin; "
                     "descendant ownership cannot be authenticated")
            self.assertEqual(record["errors"], [error])
            self.assertIn(error, result.stderr)
            with self.assertRaises(ValueError):
                IPC.check(ipc, phase)


if __name__ == "__main__":
    unittest.main()
