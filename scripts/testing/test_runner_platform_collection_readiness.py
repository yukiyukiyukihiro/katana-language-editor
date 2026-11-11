"""Real tempFS/child/socket readiness regressions; never a mock OS receipt."""

import os
import sys
import threading
import unittest

from runner_platform import InventoryError
from runner_platform.collection_readiness import CollectionReadiness
from runner_platform.collection_test_support import CollectionFixture, SAMPLE


class CollectionReadinessTests(CollectionFixture, unittest.TestCase):
    def prepare(self, mode="ready", before=""):
        ready = CollectionReadiness()
        self.addCleanup(ready.close)
        self.previous_profile = sys.getprofile()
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
        self.assertEqual((self.root / "tmp/acceptance/import-entered").is_file(), marker)
        self.assertFalse((self.root / "body-marker").exists())
        self.assertEqual([t.name for t in threading.enumerate() if t.name.startswith("oracle-leaf-")], [])
        if os.name == "posix":
            with self.assertRaises(ChildProcessError):
                os.waitpid(record["pid"], os.WNOHANG)

    def bad_frame(self, mode, error_type):
        path, ready = self.prepare(mode)
        prepared = self.prepare_launch(path)
        with self.assertRaisesRegex(AssertionError, "readiness failed"):
            self.observed_process(lambda: self.launch_prepared(prepared, seconds=0.5), TimeoutError, ready)
        self.assertIsInstance(ready.error, error_type)
        self.assertIs(type(self.last_observation.primary), TimeoutError)
        self.assertEqual(str(self.last_observation.primary), "leaf deadline exceeded (stdin/stdout/stderr/wait)")
        self.assertEqual(ready.deadline, self.last_launch["deadline"])
        self.assertEqual(self.last_launch["deadline"] - self.last_launch["started"], 0.5)
        self.assertEqual(ready.limit - ready.started, 30)
        self.assert_ownership(ready)
        return ready

    def test_fragmented_frame_reassembles_with_original_deadline(self):
        path, ready = self.prepare("fragment")
        prepared = self.prepare_launch(path)
        self.observed_process(lambda: self.launch_prepared(prepared, seconds=0.5), TimeoutError, ready)
        self.assertGreater(ready.reads, 1)
        self.assertEqual(ready.pid, self.last_observation.processes[0].pid)
        self.assertEqual(ready.deadline, self.last_launch["deadline"])
        self.assertEqual(self.last_launch["deadline"] - self.last_launch["started"], 0.5)
        self.assert_ownership(ready)

    def test_eof_without_frame_is_failure_after_real_reap(self):
        self.bad_frame("eof", EOFError)

    def test_partial_frame_eof_is_failure_after_real_reap(self):
        self.bad_frame("partial", EOFError)

    def test_wrong_nonce_is_failure_after_real_reap(self):
        self.bad_frame("nonce", ValueError)

    def test_wrong_pid_is_failure_after_real_reap(self):
        self.bad_frame("pid", ValueError)

    def test_oversize_frame_is_failure_after_real_reap(self):
        self.bad_frame("oversize", ValueError)

    def test_silent_peer_exhausts_single_total_readiness_budget(self):
        ready = self.bad_frame("silent", TimeoutError)
        self.assertGreaterEqual(ready.finished, ready.limit)

    def test_expected_exception_mismatch_still_records_all_owned_resources(self):
        path, ready = self.prepare()
        prepared = self.prepare_launch(path)
        with self.assertRaises(TimeoutError) as caught:
            self.observed_process(lambda: self.launch_prepared(prepared, seconds=0.5), ValueError, ready)
        self.assertIs(caught.exception, self.last_observation.primary)
        self.assertTrue(ready.valid)
        self.assert_ownership(ready)

    def test_callback_socket_error_preserves_unexpected_primary(self):
        path, ready = self.prepare()
        ready.close()
        with self.assertRaises(InventoryError) as caught:
            self.observed_process(lambda: self.launch(path), TimeoutError, ready)
        self.assertIs(caught.exception, self.last_observation.primary)
        self.assertIsInstance(ready.error, OSError)
        self.assertFalse(ready.valid)
        self.assert_ownership(ready, marker=False)

    def test_readiness_failure_keeps_exact_primary_evidence_notes(self):
        before = ("import sys\n"
                  "Path(__file__).with_name('late-source-link').symlink_to(MARKER.parent / 'unused')\n"
                  "(Path(sys.argv[1].split('=', 1)[1]).parent / 'transport-error.json').mkdir()")
        path, ready = self.prepare("nonce", before)
        prepared = self.prepare_launch(path)
        try:
            with self.assertRaisesRegex(AssertionError, "readiness failed"):
                self.observed_process(lambda: self.launch_prepared(prepared, seconds=0.5), TimeoutError, ready)
        finally:
            (self.testing / "late-source-link").unlink(missing_ok=True)
        primary = self.last_observation.primary
        self.assertIs(type(primary), TimeoutError)
        self.assertEqual(len(primary.__notes__), 2)
        self.assertTrue(any("transport-error evidence" in note and "FileExistsError" in note for note in primary.__notes__))
        self.assertTrue(any("source-after evidence" in note and "symlink" in note for note in primary.__notes__))
        self.assert_ownership(ready)
