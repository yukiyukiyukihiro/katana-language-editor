"""Helper UNIT tests with real childless Python processes; not Rust/UI/E2E evidence."""

import os
import signal
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from pathlib import Path

from workspace_content_oracle_process import (
    LeafProcessError, _read, run_leaf,
)
from workspace_content_oracle_test_support import LeafProcessTestSupport


class LeafProcessTests(LeafProcessTestSupport, unittest.TestCase):
    def test_unicode_echo_and_production_defaults(self):
        request = "Japanese: \u65e5\u672c\u8a9e \u2764\ufe0f\n".encode("utf-8")
        result = self.call("sys.stdout.buffer.write(sys.stdin.buffer.read());"
                           "sys.stderr.buffer.write(b'notice')", request)
        self.assertEqual((result.stdout, result.stderr, result.returncode),
                         (request, b"notice", 0))
        self.assertEqual(run_leaf.__defaults__, (8 * 1024 * 1024, 64 * 1024))

    def test_explicit_nonzero_is_returned_not_hidden(self):
        result = self.call("sys.stderr.write('explicit failure');sys.exit(17)")
        self.assertEqual((result.returncode, result.stdout, result.stderr),
                         (17, b"", b"explicit failure"))

    def test_bad_stdin_process_error_is_explicit(self):
        result = self.call("import json;json.loads(sys.stdin.buffer.read())", b"not json")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(b"JSONDecodeError", result.stderr)

    def test_full_request_and_both_output_pipes_can_progress(self):
        source = ("sys.stdout.buffer.write(b'x'*65536);sys.stdout.flush();"
                  "sys.stderr.buffer.write(b'y'*65536);sys.stderr.flush();"
                  "sys.stdout.buffer.write(sys.stdin.buffer.read())")
        request = b"z" * (512 * 1024)
        result = self.call(source, request)
        self.assertEqual(result.stdout, b"x" * 65536 + request)
        self.assertEqual(result.stderr, b"y" * 65536)

    def test_unread_stdin_times_out_and_writer_is_joined(self):
        with self.assertRaisesRegex(TimeoutError, "deadline"):
            self.call("time.sleep(30)", b"x" * (512 * 1024), seconds=0.4)

    def test_sleeping_child_times_out_and_is_reaped(self):
        start = time.monotonic()
        with self.assertRaisesRegex(TimeoutError, "deadline"):
            self.call("time.sleep(30)", seconds=0.4)
        self.assertLess(time.monotonic() - start, 3)

    def test_closed_pipes_do_not_skip_wait_deadline(self):
        with self.assertRaisesRegex(TimeoutError, "deadline"):
            self.call("os.close(0);os.close(1);os.close(2);time.sleep(30)", seconds=0.4)

    def test_exact_small_caps_are_accepted(self):
        result = self.call("os.write(1,b'x'*1024);os.write(2,b'y'*1024)",
                           stdout_limit=1024, stderr_limit=1024)
        self.assertEqual((result.stdout, result.stderr), (b"x" * 1024, b"y" * 1024))

    def test_reader_bounds_before_append_and_reports_real_closed_pipe(self):
        output = bytearray()
        command = [sys.executable, "-I", "-S", "-c", "import os;os.write(1,b'x'*1025)"]
        with subprocess.Popen(command, stdout=subprocess.PIPE, shell=False, bufsize=0) as child:
            with self.assertRaisesRegex(LeafProcessError, "stdout overflow"):
                _read(child.stdout, output, 1024, "stdout", threading.Event())
            self.assertLessEqual(len(output), 1024)
            child.stdout.close()
            with self.assertRaises((OSError, ValueError)):
                _read(child.stdout, output, 1024, "stdout", threading.Event())
            self.assertEqual(child.wait(timeout=5), 0)

    def test_each_overflow_wakes_before_child_exit_or_deadline(self):
        for fd, name in ((1, "stdout"), (2, "stderr")):
            with self.subTest(pipe=name):
                start = time.monotonic()
                with self.assertRaisesRegex(LeafProcessError, name + " overflow"):
                    self.call(f"os.write({fd},b'x'*1025);time.sleep(30)", seconds=10,
                              stdout_limit=1024, stderr_limit=1024)
                self.assertLess(time.monotonic() - start, 3)

    def test_both_pipes_overflow_without_deadlock(self):
        source = ("import threading;"
                  "threading.Thread(target=lambda:os.write(1,b'x'*65536)).start();"
                  "threading.Thread(target=lambda:os.write(2,b'y'*65536)).start();"
                  "time.sleep(30)")
        with self.assertRaisesRegex(LeafProcessError, "(stdout|stderr) overflow"):
            self.call(source, stdout_limit=1024, stderr_limit=1024)

    def test_broken_stdin_is_not_accepted_even_with_exit_zero(self):
        with self.assertRaisesRegex(LeafProcessError, "stdin:.*(BrokenPipe|OSError)"):
            self.call("os.close(0);time.sleep(30)", b"x" * (512 * 1024))

    def test_launch_error_is_explicit(self):
        numbers = (getattr(signal, name, None) for name in ("SIGINT", "SIGTERM", "SIGALRM"))
        handlers = {number: signal.getsignal(number) for number in numbers if number is not None}
        with tempfile.TemporaryDirectory() as directory:
            with self.assertRaisesRegex(LeafProcessError, "launch failed"):
                run_leaf([str(Path(directory) / "missing")], b"", time.monotonic() + 5)
        self.assertEqual({number: signal.getsignal(number) for number in handlers}, handlers)

    def test_invalid_arguments_reject_before_real_spawn(self):
        with tempfile.TemporaryDirectory() as directory:
            marker = Path(directory) / "spawned"
            command = [sys.executable, "-I", "-S", "-c",
                       "import pathlib,sys;pathlib.Path(sys.argv[1]).touch()", str(marker)]
            cases = [{"request": b"x" * (512 * 1024 + 1)}, {"request": "not bytes"},
                     {"stdout_limit": 0}, {"stderr_limit": -1}, {"stdout_limit": True},
                     {"stderr_limit": 1.5}, {"absolute_monotonic_deadline": float("nan")},
                     {"absolute_monotonic_deadline": float("inf")},
                     {"absolute_monotonic_deadline": float("-inf")},
                     {"absolute_monotonic_deadline": 10**1000},
                     {"absolute_monotonic_deadline": -(10**1000)},
                     {"absolute_monotonic_deadline": True}, {"command": []},
                     {"command": "echo shell forbidden"}, {"command": ["bad\0path"]},
                     {"command": [sys.executable, 1]}, {"command": None}]
            for changes in cases:
                arguments = dict(command=command, request=b"",
                                 absolute_monotonic_deadline=time.monotonic() + 5)
                arguments.update(changes)
                with self.subTest(changes=changes), self.assertRaises(ValueError):
                    run_leaf(**arguments)
            self.assertFalse(marker.exists())

    def test_expired_deadline_rejects_before_launch(self):
        with self.assertRaisesRegex(TimeoutError, "before launch"):
            run_leaf(["nonexistent-executable"], b"", time.monotonic() - 1)

    def test_shell_metacharacters_are_literal_arguments(self):
        argument = "; echo unexpected && $HOME | cat"
        result = run_leaf([sys.executable, "-I", "-S", "-c",
                           "import sys;sys.stdout.write(sys.argv[1])", argument],
                          b"", time.monotonic() + 5)
        self.assertEqual(result.stdout.decode(), argument)

    @unittest.skipUnless(os.name == "posix", "POSIX SIGTERM escalation")
    def test_ignored_terminate_is_killed_after_grace_and_reaped(self):
        children, cancelled = [], []

        def cancel(_number, _frame):
            cancelled.append(time.monotonic())
            raise TimeoutError("ready cancellation")

        def capture(frame, event, _result):
            if (event == "return" and not children
                    and frame.f_code is subprocess.Popen.__init__.__code__):
                children.append(frame.f_locals["self"])

        previous_handler = signal.signal(signal.SIGALRM, cancel)
        previous_profile = sys.getprofile()
        try:
            sys.setprofile(capture)
            with self.assertRaisesRegex(TimeoutError, "ready cancellation"):
                self.call("import signal;signal.signal(signal.SIGTERM,signal.SIG_IGN);"
                          "os.kill(os.getppid(),signal.SIGALRM);time.sleep(30)")
            self.assertEqual(len(cancelled), 1)
            elapsed = time.monotonic() - cancelled[0]
            self.assertGreaterEqual(elapsed, 1)
            self.assertIs(signal.getsignal(signal.SIGALRM), cancel)
            self.assertEqual(len(children), 1)
            child = children[0]
            self.assertEqual(child.returncode, -signal.SIGKILL)
            with self.assertRaises(ChildProcessError):
                os.waitpid(child.pid, os.WNOHANG)
            self.assertFalse(any(t.name.startswith(f"oracle-leaf-{child.pid}-")
                                 for t in threading.enumerate()))
        finally:
            sys.setprofile(previous_profile)
            signal.signal(signal.SIGALRM, previous_handler)
            for child in children:
                self.recover(child)

    @unittest.skipUnless(hasattr(signal, "setitimer"), "POSIX interruption")
    def test_interruption_cleans_up_before_reraising(self):
        def interrupt(_number, _frame):
            raise KeyboardInterrupt("unit interruption")

        previous = signal.signal(signal.SIGALRM, interrupt)
        try:
            signal.setitimer(signal.ITIMER_REAL, 0.4)
            with self.assertRaisesRegex(KeyboardInterrupt, "unit interruption"):
                self.call("time.sleep(30)")
        finally:
            signal.setitimer(signal.ITIMER_REAL, 0)
            signal.signal(signal.SIGALRM, previous)


if __name__ == "__main__":
    unittest.main()
