"""Cleanup ownership UNIT tests; not Rust/UI/E2E evidence."""

import os
import signal
import subprocess
import sys
import threading
import time
import unittest

from workspace_content_oracle_process import LeafCleanupError, _cleanup
from workspace_content_oracle_test_support import LeafProcessTestSupport


class LeafProcessCleanupTests(LeafProcessTestSupport, unittest.TestCase):
    @unittest.skipUnless(os.name == "posix", "POSIX cleanup interruption")
    def test_cleanup_interruption_combines_original_and_still_reaps(self):
        interrupted = []

        def cancel(_number, _frame):
            raise KeyboardInterrupt("cleanup interruption")

        def interrupt(frame, event, _result):
            if event == "call" and frame.f_code is _cleanup.__code__:
                interrupted.append(frame.f_locals["process"])
                signal.raise_signal(signal.SIGALRM)

        previous_handler = signal.signal(signal.SIGALRM, cancel)
        previous_profile = sys.getprofile()
        try:
            sys.setprofile(interrupt)
            with self.assertRaisesRegex(LeafCleanupError,
                                        "TimeoutError.*cleanup failed.*KeyboardInterrupt") as raised:
                self.call("time.sleep(30)", seconds=0.4)
            self.assertTrue(raised.exception.cleanup_complete)
            child = raised.exception.process
            self.assertEqual(interrupted, [child])
            self.assertIsInstance(raised.exception.primary_error, TimeoutError)
            self.assertIsNotNone(child.returncode)
            with self.assertRaises(ChildProcessError):
                os.waitpid(child.pid, os.WNOHANG)
        finally:
            sys.setprofile(previous_profile)
            signal.signal(signal.SIGALRM, previous_handler)
            for child in interrupted:
                self.recover(child)

    @unittest.skipUnless(os.name == "posix", "POSIX cleanup ownership")
    def test_unjoined_worker_keeps_sole_pipe_close_ownership(self):
        child, release, entered = self.cleanup_child(), threading.Event(), threading.Event()

        def reader():
            try:
                entered.set()
                child.stdout.read(1)
                release.wait()
            finally:
                child.stdout.close()

        thread = threading.Thread(target=reader, daemon=True, name=f"oracle-leaf-{child.pid}-stdout")
        thread.start()
        try:
            self.assertTrue(entered.wait(5))
            start = time.monotonic()
            primary = TimeoutError("unit deadline")
            with self.assertRaises(LeafCleanupError) as raised:
                _cleanup(child, {"stdout": thread}, threading.Event(), primary)
            self.assertLess(time.monotonic() - start, 4)
            self.assertFalse(raised.exception.cleanup_complete)
            self.assertIs(raised.exception.primary_error, primary)
            self.assertIs(raised.exception.process, child)
            self.assertEqual(raised.exception.threads, (thread,))
            self.assertIsNotNone(child.returncode)
            self.assertTrue(thread.is_alive())
            self.assertFalse(child.stdout.closed)
        finally:
            release.set()
            self.recover(child, (thread,))

    @unittest.skipUnless(os.name == "posix", "POSIX interrupted kill")
    def test_unwaited_real_child_reports_incomplete_without_parent_pipe_close(self):
        child, entered = self.cleanup_child(), threading.Event()

        def reader():
            try:
                entered.set()
                child.stdout.read(1)
            finally:
                child.stdout.close()

        def cancel(_number, _frame):
            raise KeyboardInterrupt("kill interrupted")

        def interrupt(frame, event, _result):
            if (event == "call" and frame.f_code is subprocess.Popen.kill.__code__
                    and frame.f_locals["self"] is child):
                signal.raise_signal(signal.SIGALRM)

        thread = threading.Thread(target=reader, daemon=True, name=f"oracle-leaf-{child.pid}-stdout")
        thread.start()
        previous_handler = signal.signal(signal.SIGALRM, cancel)
        previous_profile = sys.getprofile()
        try:
            self.assertTrue(entered.wait(5))
            sys.setprofile(interrupt)
            start = time.monotonic()
            with self.assertRaisesRegex(LeafCleanupError, "kill interrupted") as raised:
                _cleanup(child, {"stdout": thread}, threading.Event(), TimeoutError("deadline"))
            self.assertLess(time.monotonic() - start, 4)
            self.assertFalse(raised.exception.cleanup_complete)
            self.assertIsNone(child.returncode)
            self.assertFalse(child.stdout.closed)
            self.assertTrue(thread.is_alive())
        finally:
            sys.setprofile(previous_profile)
            signal.signal(signal.SIGALRM, previous_handler)
            self.recover(child, (thread,))
