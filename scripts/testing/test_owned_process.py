"""Real child graphs for the owned launcher. No native clipboard or Docker."""

import importlib.util
import json
import os
import signal
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from pathlib import Path

from owned_process_test_contract import assert_unsupported, require_live


DIRECTORY = Path(__file__).resolve().parent / "isolated-linux"
LAUNCHER = DIRECTORY / "owned_process.py"
SPEC = importlib.util.spec_from_file_location("owned_ipc_test", DIRECTORY / "owned_process_ipc.py")
IPC = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(IPC)
PULSE = threading.Event()


def until(predicate, seconds=15):
    deadline = time.monotonic() + seconds
    while not predicate():
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise AssertionError("readiness/cleanup deadline expired")
        PULSE.wait(min(0.01, remaining))


def graph(role, directory, behavior):
    root = Path(directory)
    if behavior == "stubborn":
        for number in (signal.SIGINT, signal.SIGTERM):
            signal.signal(number, signal.SIG_IGN)
        if os.name == "nt":
            signal.signal(signal.SIGBREAK, signal.SIG_IGN)
    if role != "grandchild":
        child_role = "child" if role == "command" else "grandchild"
        child = subprocess.Popen([sys.executable, "-B", __file__, "graph",
                                  child_role, str(root), behavior])
        until(lambda: (root / (child_role + ".json")).exists())
    (root / (role + ".json")).write_text(json.dumps(os.getpid()), encoding="ascii")
    if role == "command" and behavior in ("leader-first", "failure-first"):
        return 7 if behavior == "failure-first" else 0
    if role == "child" and behavior == "child-first":
        return 0
    if role == "command" and behavior == "grandchild-first":
        child.wait()
        return 0
    if role == "grandchild" and behavior == "grandchild-first":
        return 0
    if role == "child" and behavior == "grandchild-first":
        child.wait()
        return 0
    threading.Event().wait()
    return 0


class OwnedProcessTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.ipc = self.root / "ipc"
        self.ipc.mkdir(mode=0o700)
        self.token = IPC.create(self.ipc)
        self.phase = "1"
        IPC.prepare(self.ipc, self.phase)
        self.work = self.root / "work"
        self.work.mkdir()

    def launch(self, command, name="validate"):
        if sys.platform == "darwin":
            command = [sys.executable, "-B", "-c",
                       "from pathlib import Path; import os, sys; "
                       "Path(sys.argv[1]).touch(); os.execv(sys.argv[2], sys.argv[2:])",
                       str(self.work / "unsupported-command-marker"), *command]
        flags = subprocess.CREATE_NEW_PROCESS_GROUP if os.name == "nt" else 0
        process = subprocess.Popen(
            [sys.executable, "-B", str(LAUNCHER), "run", str(self.ipc), self.token,
             self.phase, name, "--", *command],
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
            creationflags=flags,
        )
        self.addCleanup(self.collect_if_needed, process)
        return process

    def collect_if_needed(self, process):
        if process.poll() is None:
            IPC.request(self.ipc, self.phase, 143)
        process.communicate(timeout=20)

    def start_graph(self, behavior="stubborn", name="materialize"):
        process = self.launch([sys.executable, "-B", __file__, "graph", "command",
                               str(self.work), behavior], name)
        until(lambda: (self.work / "command.json").exists() or process.poll() is not None)
        return process

    def collect(self, process, expected):
        if sys.platform == "darwin":
            request = self.ipc / self.phase / "stop.json"
            pending = IPC.read(request) if request.exists() else 0
            record = assert_unsupported(self, process, IPC, self.ipc, self.phase, pending=None)
            # 早期拒否後の要求は受理済み signal として扱わない。
            self.assertIn(record["pending_signal"], (0, pending))
            self.assertFalse((self.work / "unsupported-command-marker").exists())
            self.assertEqual(list(self.work.glob("*.json")), [])
            return record
        stdout, stderr = process.communicate(timeout=20)
        self.assertEqual(process.returncode, expected, stdout + stderr)
        record = IPC.check(self.ipc, self.phase)
        self.assertTrue(record["direct_child_waited"])
        self.assertEqual(record["errors"], [])
        self.assertEqual(record["identity"]["kind"],
                         "windows-job" if os.name == "nt" else "posix-session")
        if os.name == "posix":
            with self.assertRaises(ProcessLookupError):
                os.killpg(record["identity"]["group"], 0)
        return record

    def test_normal_and_failed_commands_preserve_result(self):
        for code in (0, 7):
            with self.subTest(code=code):
                if code:
                    self.phase = "2"
                    IPC.prepare(self.ipc, self.phase)
                record = self.collect(self.launch([sys.executable, "-c", f"raise SystemExit({code})"]), code)
                if sys.platform != "darwin":
                    self.assertEqual(record["returncode"], code)

    def test_pending_stop_before_registration_prevents_command(self):
        IPC.request(self.ipc, self.phase, 143)
        marker = self.work / "must-not-run"
        command = [sys.executable, "-c", "from pathlib import Path; import sys; Path(sys.argv[1]).touch()", str(marker)]
        record = self.collect(self.launch(command), 143)
        self.assertEqual(record["pending_signal"], 143)
        self.assertFalse(marker.exists())

    def test_stop_during_registration_is_not_lost(self):
        process = self.launch([sys.executable, "-c", "import threading; threading.Event().wait()"])
        IPC.request(self.ipc, self.phase, 130)
        self.collect(process, 130)

    def test_parent_only_signal_collects_stubborn_grandchildren(self):
        process = self.start_graph()
        if sys.platform == "darwin":
            self.collect(process, 125)
            return
        require_live(self, process)
        if os.name == "nt":
            process.send_signal(signal.CTRL_BREAK_EVENT)
        else:
            process.send_signal(signal.SIGTERM)
        self.collect(process, 143)

    def test_repeated_requests_and_unrelated_process_survive(self):
        sentinel = subprocess.Popen([sys.executable, "-c", "import threading; threading.Event().wait()"])
        try:
            process = self.start_graph()
            for code in (130, 143, 130):
                IPC.request(self.ipc, self.phase, code)
            self.collect(process, 130)
            self.assertIsNone(sentinel.poll())
        finally:
            sentinel.terminate()
            sentinel.wait(timeout=10)

    def test_leader_first_exit_still_collects_descendants(self):
        self.collect(self.start_graph("leader-first"), 0)

    def test_failed_leader_still_collects_descendants(self):
        self.collect(self.start_graph("failure-first"), 7)

    def test_child_first_exit_still_collects_grandchild(self):
        process = self.start_graph("child-first")
        IPC.request(self.ipc, self.phase, 143)
        self.collect(process, 143)

    def test_grandchild_first_exit(self):
        self.collect(self.start_graph("grandchild-first"), 0)

    def test_build_client_plugin_graph_has_separate_phase_identity(self):
        process = self.start_graph(name="build")
        IPC.request(self.ipc, self.phase, 143)
        record = self.collect(process, 143)
        self.assertEqual(record["phase"], "build")

    def test_completed_real_phase_releases_lock_and_ipc(self):
        lock = self.root / "lock"
        self.assertTrue(IPC.acquire(self.ipc, lock, self.token))
        self.collect(self.launch([sys.executable, "-c", "pass"]), 0)
        if sys.platform == "darwin":
            with self.assertRaises(ValueError):
                IPC.finalize(self.ipc, self.token)
            self.assertTrue(lock.exists())
            self.assertTrue(self.ipc.exists())
            return
        IPC.finalize(self.ipc, self.token)
        self.assertFalse(lock.exists())
        self.assertFalse(self.ipc.exists())


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "graph":
        raise SystemExit(graph(*sys.argv[2:]))
    unittest.main()
