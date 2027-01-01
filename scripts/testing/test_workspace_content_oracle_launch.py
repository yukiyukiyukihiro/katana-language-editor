"""Launch lifecycle UNIT tests; not Rust/UI/E2E evidence."""

import os
import signal
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from pathlib import Path

from workspace_content_oracle_process import run_leaf
from workspace_content_oracle_test_support import LeafProcessTestSupport


class LeafProcessLaunchTests(LeafProcessTestSupport, unittest.TestCase):
    @unittest.skipUnless(os.name == "posix", "POSIX startup cancellation")
    def test_constructor_return_cancellation_is_owned_reaped_and_restored(self):
        def alarm(_number, _frame):
            raise KeyboardInterrupt("startup alarm")

        for number, handler in ((signal.SIGINT, signal.default_int_handler),
                                (signal.SIGALRM, alarm)):
            with self.subTest(signal=number):
                children = []
                previous_handler = signal.signal(number, handler)
                previous_profile = sys.getprofile()

                def interrupt(frame, event, _result):
                    if (event == "return" and not children
                            and frame.f_code is subprocess.Popen.__init__.__code__):
                        children.append(frame.f_locals["self"])
                        signal.raise_signal(number)

                try:
                    sys.setprofile(interrupt)
                    with self.assertRaises(KeyboardInterrupt):
                        run_leaf([sys.executable, "-I", "-S", "-c",
                                  "import time;time.sleep(30)"], b"", time.monotonic() + 5)
                    self.assertIs(signal.getsignal(number), handler)
                    self.assertEqual(len(children), 1)
                    self.assertIsNotNone(children[0].returncode)
                    with self.assertRaises(ChildProcessError):
                        os.waitpid(children[0].pid, os.WNOHANG)
                finally:
                    sys.setprofile(previous_profile)
                    signal.signal(number, previous_handler)
                    for child in children:
                        if child.poll() is None:
                            child.kill()
                        child.wait(timeout=5)
                        for pipe in (child.stdin, child.stdout, child.stderr):
                            pipe.close()

    @unittest.skipUnless(os.name == "posix", "POSIX ignored cancellation")
    def test_ignored_sigint_is_not_changed_by_launch_guard(self):
        children = []
        previous_handler = signal.signal(signal.SIGINT, signal.SIG_IGN)
        previous_profile = sys.getprofile()

        def interrupt(frame, event, _result):
            if (event == "return" and not children
                    and frame.f_code is subprocess.Popen.__init__.__code__):
                children.append(frame.f_locals["self"])
                self.assertEqual(signal.getsignal(signal.SIGINT), signal.SIG_IGN)
                signal.raise_signal(signal.SIGINT)

        try:
            sys.setprofile(interrupt)
            result = run_leaf([sys.executable, "-I", "-S", "-c", "pass"],
                              b"", time.monotonic() + 5)
            self.assertEqual(result.returncode, 0)
            self.assertEqual(signal.getsignal(signal.SIGINT), signal.SIG_IGN)
            self.assertEqual(len(children), 1)
        finally:
            sys.setprofile(previous_profile)
            signal.signal(signal.SIGINT, previous_handler)
            for child in children:
                self.recover(child)

    def test_background_thread_is_rejected_before_process_creation(self):
        errors = []
        with tempfile.TemporaryDirectory() as directory:
            marker = Path(directory) / "spawned"

            def invoke():
                try:
                    run_leaf([sys.executable, "-I", "-S", "-c",
                              "import pathlib,sys;pathlib.Path(sys.argv[1]).touch()",
                              str(marker)], b"", time.monotonic() + 5)
                except BaseException as error:
                    errors.append(error)

            thread = threading.Thread(target=invoke)
            thread.start()
            thread.join(5)
            self.assertFalse(thread.is_alive())
            self.assertEqual(len(errors), 1)
            self.assertIsInstance(errors[0], ValueError)
            self.assertIn("main thread", str(errors[0]))
            self.assertFalse(marker.exists())
