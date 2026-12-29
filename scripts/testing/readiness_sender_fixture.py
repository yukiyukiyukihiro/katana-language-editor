import os
import subprocess
import sys
import threading
import time
import unittest

from runner_platform import InventoryError
from runner_platform.collection_contract import exclusive_json
from runner_platform.collection_readiness import CollectionReadiness
from runner_platform.collection_test_support import DeadlineCollectionFixture, SAMPLE


class ReadinessSender:
    def run_sender(self, source, timeout=5):
        process = subprocess.Popen([sys.executable, "-I", "-S", "-B", "-c", source])
        self.sender_process = process
        started = time.monotonic()
        primary, errors = None, []
        try:
            process.wait(timeout=timeout)
            return process
        except BaseException as error:
            primary = error
            raise
        finally:
            cleanup_started = time.monotonic()
            try:
                if process.poll() is None:
                    process.kill()
            except BaseException as error:
                errors.append(error)
            try:
                process.wait(timeout=5)
            except BaseException as error:
                errors.append(error)
            directory = self.root / "tmp/acceptance"
            directory.mkdir(parents=True, exist_ok=True)
            exclusive_json(directory / "sender-ownership.json", dict(
                pid=process.pid, started=started, timeout=timeout,
                cleanup_started=cleanup_started, finished=time.monotonic(),
                returncode=process.returncode, primary=repr(primary),
                cleanup_errors=[repr(error) for error in errors]))
            if errors:
                raise RuntimeError("sender cleanup failed: " + repr(errors)) from primary

    def prepare(self, mode="ready", before=""):
        ready = CollectionReadiness()
        self.addCleanup(ready.close)
        self.previous_profile = sys.getprofile()
        self.monitoring = getattr(sys, "monitoring", None)
        if self.monitoring is not None:
            self.previous_tools = tuple(self.monitoring.get_tool(tool) for tool in (3, 4))
        self.write("test_sample.py", SAMPLE + ready.source(before, mode))
        inventory, _ = self.reviewed()
        path, _ = self.context(inventory)
        return path, ready

    def assert_ownership(self, ready, marker=True):
        observation = self.last_observation
        self.assertEqual(len(observation.records), 1)
        record = observation.records[0]
        self.assertTrue(record["complete"])
        self.assertEqual(record["returncode"], record["repeated_wait"])
        self.assertTrue(all(record["pipes_closed"].values()))
        self.assertEqual(record["workers_alive"], dict(stdout=False, stderr=False, stdin=False, wait=False))
        self.assertTrue(all(ready.record()["sockets_closed"]))
        self.assertIs(sys.getprofile(), self.previous_profile)
        if self.monitoring is not None:
            self.assertEqual(tuple(self.monitoring.get_tool(tool) for tool in (3, 4)), self.previous_tools)
        self.assertEqual((self.root / "tmp/acceptance/import-entered").is_file(), marker)
        self.assertFalse((self.root / "body-marker").exists())
        self.assertEqual([t.name for t in threading.enumerate() if t.name.startswith("oracle-leaf-")], [])
        if os.name == "posix":
            with self.assertRaises(ChildProcessError):
                os.waitpid(record["pid"], os.WNOHANG)

    def bad_frame(self, mode, error_type):
        path, ready = self.prepare(mode)
        prepared = self.prepare_launch(path)
        with self.assertRaisesRegex(AssertionError, "readiness failed") as failure:
            self.observed_process(lambda: self.launch_prepared(prepared, seconds=0.5), TimeoutError, ready)
        detail = str(failure.exception)
        for field in ("launch", "popen_entered_at", "popen_returned_at", "import_marker_present"):
            self.assertIn(repr(field), detail)
        self.assertIsInstance(ready.error, error_type, detail)
        self.assertIs(type(self.last_observation.primary), TimeoutError)
        self.assertEqual(str(self.last_observation.primary), "leaf deadline exceeded (stdin/stdout/stderr/wait)")
        self.assertEqual(ready.deadline, self.last_launch["deadline"])
        self.assertEqual(self.last_launch["deadline"] - self.last_launch["started"], 0.5)
        self.assertEqual(ready.record()["limit"], ready.deadline)
        self.assertFalse(ready.valid)
        self.assertIsNone(ready.ready_at)
        if error_type is not TimeoutError:
            self.assertLess(ready.failed_at, ready.deadline)
        self.assert_ownership(ready)
        return ready
