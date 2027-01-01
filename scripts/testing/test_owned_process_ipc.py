"""Real filesystem ownership tests; no mocks or external build tools."""

import importlib.util
import tempfile
import unittest
from pathlib import Path


DIRECTORY = Path(__file__).resolve().parent / "isolated-linux"
SPEC = importlib.util.spec_from_file_location("owned_ipc", DIRECTORY / "owned_process_ipc.py")
IPC = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(IPC)


class OwnedIpcTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.ipc = self.root / "ipc"
        self.ipc.mkdir(mode=0o700)
        self.token = IPC.create(self.ipc)
        self.lock = self.root / "lock"

    def test_foreign_capability_cannot_request_or_dispose(self):
        with self.assertRaises(ValueError):
            IPC.validate(self.ipc, "0" * 64)
        self.assertTrue(self.ipc.exists())

    def test_conflicting_lock_is_never_removed(self):
        self.lock.mkdir()
        marker = self.lock / "other-run"
        marker.touch()
        self.assertFalse(IPC.acquire(self.ipc, self.lock, self.token))
        IPC.finalize(self.ipc, self.token)
        self.assertTrue(marker.exists())

    def test_confirmed_empty_run_releases_own_lock_and_ipc(self):
        self.assertTrue(IPC.acquire(self.ipc, self.lock, self.token))
        IPC.finalize(self.ipc, self.token)
        self.assertFalse(self.lock.exists())
        self.assertFalse(self.ipc.exists())

    def test_uncertain_phase_retains_lock_and_diagnostics(self):
        self.assertTrue(IPC.acquire(self.ipc, self.lock, self.token))
        IPC.prepare(self.ipc, "1")
        IPC.write(self.ipc / "1/result.json", {"cleanup_complete": False})
        with self.assertRaises(ValueError):
            IPC.finalize(self.ipc, self.token)
        self.assertTrue(self.lock.exists())
        self.assertTrue((self.ipc / "1/result.json").exists())

    def test_unknown_ipc_file_retains_lock(self):
        self.assertTrue(IPC.acquire(self.ipc, self.lock, self.token))
        (self.ipc / "foreign").touch()
        with self.assertRaises(ValueError):
            IPC.finalize(self.ipc, self.token)
        self.assertTrue(self.lock.exists())

    def test_replaced_lock_directory_is_not_removed(self):
        self.assertTrue(IPC.acquire(self.ipc, self.lock, self.token))
        self.lock.rename(self.root / "original-lock")
        self.lock.mkdir()
        marker = self.lock / "other-owner"
        marker.touch()
        with self.assertRaises(ValueError):
            IPC.finalize(self.ipc, self.token)
        self.assertTrue(marker.exists())
        self.assertTrue(self.ipc.exists())

    def test_incomplete_acquisition_does_not_authorize_removal(self):
        self.lock.mkdir()
        IPC.write(self.ipc / "lock.json", {"state": "acquiring"})
        with self.assertRaises((ValueError, KeyError)):
            IPC.finalize(self.ipc, self.token)
        self.assertTrue(self.lock.exists())

    def test_forged_success_without_registration_retains_lock(self):
        self.assertTrue(IPC.acquire(self.ipc, self.lock, self.token))
        IPC.prepare(self.ipc, "1")
        IPC.write(self.ipc / "1/result.json", {"cleanup_complete": True})
        with self.assertRaises(ValueError):
            IPC.finalize(self.ipc, self.token)
        self.assertTrue(self.lock.exists())
        self.assertTrue(self.ipc.exists())


if __name__ == "__main__":
    unittest.main()
