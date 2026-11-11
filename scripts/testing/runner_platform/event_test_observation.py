"""Observe real childless collection waits without replacing process methods."""

import subprocess
import sys

from .collection_contract import exclusive_json


class CollectionCapture:
    def __init__(self, fixture):
        self.fixture = fixture
        self.processes, self.waits = [], {}

    def profile(self, frame, event, value):
        if event != "return":
            return
        if frame.f_code is subprocess.Popen.__init__.__code__:
            self.processes.append(frame.f_locals["self"])
        if frame.f_code is subprocess.Popen.wait.__code__:
            process = frame.f_locals["self"]
            self.waits.setdefault(process.pid, []).append(value)

    def run(self, action):
        previous = sys.getprofile()
        sys.setprofile(self.profile)
        try:
            result = action()
        finally:
            sys.setprofile(previous)
        records = [self.record(process) for process in self.processes]
        self.fixture.assertTrue(records)
        path = self.fixture.root / "tmp/acceptance/event-collection-waits.json"
        exclusive_json(path, dict(kind="childless_collection_waits", records=records))
        return result

    def record(self, process):
        waits = self.waits.get(process.pid, [])
        self.fixture.assertTrue(waits)
        self.fixture.assertTrue(all(code == process.returncode for code in waits))
        self.fixture.assertIsNotNone(process.returncode)
        repeated = process.wait(timeout=0)
        self.fixture.assertEqual(repeated, process.returncode)
        pipes = {name: getattr(process, name).closed for name in ("stdin", "stdout", "stderr")}
        self.fixture.assertTrue(all(pipes.values()))
        return dict(pid=process.pid, returncode=process.returncode, actual_wait_returns=waits,
                    repeated_wait=repeated, pipes_closed=pipes)
