"""Real tempFS/child/socket readiness regressions; never a mock OS receipt."""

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
from readiness_sender_fixture import ReadinessSender


class CollectionReadinessTests(ReadinessSender, DeadlineCollectionFixture, unittest.TestCase):
    def test_fragmented_frame_reassembles_with_original_deadline(self):
        path, ready = self.prepare("fragment")
        prepared = self.prepare_launch(path)
        self.observed_process(lambda: self.launch_prepared(prepared, seconds=0.5), TimeoutError, ready)
        self.assertGreater(ready.reads, 1)
        self.assertEqual(ready.pid, self.last_observation.processes[0].pid)
        self.assertEqual(ready.deadline, self.last_launch["deadline"])
        self.assertEqual(self.last_launch["deadline"] - self.last_launch["started"], 0.5)
        self.assertLessEqual(ready.frame_at, ready.ready_at)
        self.assertLess(ready.frame_at, ready.deadline)
        self.assertLess(ready.ready_at, ready.deadline)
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
        self.assertEqual(ready.record()["sockets_closed"], [True, True])
        self.assertEqual(ready.reads, 0)
        self.assertGreaterEqual(ready.failed_at, ready.deadline)

    def test_valid_frame_is_rejected_when_acceptance_crosses_deadline(self):
        ready = CollectionReadiness()
        self.addCleanup(ready.close)
        sender = ("import os, socket\n"
                  f"with socket.create_connection({ready.address!r}, timeout=5) as channel:\n"
                  f" channel.sendall(({ready.nonce!r} + ':' + str(os.getpid()) + '\\n').encode())\n")
        process = self.run_sender(sender)
        self.assertEqual(process.returncode, 0)
        started = time.monotonic()
        deadline = started + 0.5
        received = []
        elapsed = threading.Event()

        def delay_acceptance(frame, event, value):
            # 実フレームの検証直後に、期限をまたぐスケジューリング遅延を再現する。
            if event == "return" and frame.f_code is CollectionReadiness.receive.__code__ and value is not None:
                received.append(value)
                while (remaining := deadline - time.monotonic()) > 0:
                    elapsed.wait(remaining)

        previous = sys.getprofile()
        sys.setprofile(delay_acceptance)
        try:
            ready.wait(process, deadline)
        finally:
            sys.setprofile(previous)
        directory = self.root / "tmp/acceptance"
        directory.mkdir(parents=True, exist_ok=True)
        exclusive_json(directory / "late-valid-frame.json", dict(
            started=started, received=received, readiness=ready.record(),
            pid=process.pid, returncode=process.returncode, repeated_wait=process.wait(timeout=0)))
        self.assertEqual(len(received), 1)
        self.assertLess(received[0], deadline)
        self.assertGreater(ready.reads, 1)
        self.assertGreaterEqual(ready.failed_at, deadline)
        self.assertIsInstance(ready.error, TimeoutError)
        self.assertFalse(ready.valid)
        self.assertIsNone(ready.ready_at)
        self.assertEqual(ready.record()["sockets_closed"], [True, True])

    def test_stalled_sender_timeout_kills_and_reaps_actual_child(self):
        marker = self.root / "sender-entered"
        with self.assertRaises(subprocess.TimeoutExpired):
            self.run_sender("from pathlib import Path\n"
                            f"Path({str(marker)!r}).touch()\n"
                            "import threading\nthreading.Event().wait()\n", timeout=0.5)
        process = self.sender_process
        self.assertTrue(marker.is_file())
        self.assertIsNotNone(process.returncode)
        self.assertNotEqual(process.returncode, 0)
        self.assertEqual(process.wait(timeout=0), process.returncode)
        if os.name == "posix":
            with self.assertRaises(ChildProcessError):
                os.waitpid(process.pid, os.WNOHANG)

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
        self.assertIsInstance(ready.error, ValueError,
                              self.last_observation.readiness_failure(ready.record()))
        self.assertLess(ready.failed_at, ready.deadline)
        self.assertIs(type(primary), TimeoutError)
        self.assertEqual(len(primary.__notes__), 2)
        self.assertTrue(any("transport-error evidence" in note and "FileExistsError" in note for note in primary.__notes__))
        self.assertTrue(any("source-after evidence" in note and "symlink" in note for note in primary.__notes__))
        self.assert_ownership(ready)
