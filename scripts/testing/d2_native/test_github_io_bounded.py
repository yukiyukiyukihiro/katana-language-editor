"""Bounded GitHub API reads reap real children and close their pipes."""

import errno
import os
from pathlib import Path
import sys
import tempfile
import time
import unittest

from . import github_io
from . import github_io_process_probe as probe


def child_command(pid_path, *, infinite=False):
    body = (
        "from pathlib import Path; import os, sys, time; "
        f"Path({str(pid_path)!r}).write_text(str(os.getpid())); "
        + ("sys.stdout.write('x' * (1024 * 1024 * 8)); sys.stdout.flush(); time.sleep(30)"
           if infinite else "sys.stdout.write('ok'); sys.stdout.flush()")
    )
    return [sys.executable, "-c", body]


def assert_dead(test, process):
    test.assertIsNotNone(process.returncode)
    if sys.platform == "win32":
        import _winapi

        test.assertEqual(_winapi.WaitForSingleObject(process._handle, 0), _winapi.WAIT_OBJECT_0)
    else:
        try:
            os.kill(process.pid, 0)
        except OSError as exc:
            test.assertEqual(exc.errno, errno.ESRCH)
        else:
            test.fail(f"child {process.pid} is still alive")
    test.assertTrue(process.stdout.closed)


class BoundedApiProcessTests(unittest.TestCase):
    def setUp(self):
        probe.RecordingPopen.instances.clear()

    def test_windows_owned_handle_signaled_exit_query_pure_unit(self):
        from types import SimpleNamespace
        from unittest.mock import Mock, patch

        handle = object()
        process = SimpleNamespace(_handle=handle, returncode=0,
                                  stdout=SimpleNamespace(closed=True))
        api = SimpleNamespace(WAIT_OBJECT_0=0, WaitForSingleObject=Mock(return_value=0))
        with (patch.object(sys, "platform", "win32"),
              patch.dict(sys.modules, {"_winapi": api}),
              patch.object(os, "kill") as kill):
            assert_dead(self, process)
        api.WaitForSingleObject.assert_called_once_with(handle, 0)
        kill.assert_not_called()

    def test_windows_owned_handle_timeout_unknown_and_error_fail_closed_pure_unit(self):
        from types import SimpleNamespace
        from unittest.mock import Mock, call, patch

        handle = object()
        process = SimpleNamespace(_handle=handle, returncode=0,
                                  stdout=SimpleNamespace(closed=True))
        api = SimpleNamespace(WAIT_OBJECT_0=0, WaitForSingleObject=Mock(
            side_effect=[258, -1, OSError("owned handle query failed")]))
        with (patch.object(sys, "platform", "win32"),
              patch.dict(sys.modules, {"_winapi": api}),
              patch.object(os, "kill") as kill):
            with self.assertRaises(AssertionError):
                assert_dead(self, process)
            with self.assertRaises(AssertionError):
                assert_dead(self, process)
            with self.assertRaisesRegex(OSError, "owned handle query failed"):
                assert_dead(self, process)
        self.assertEqual(api.WaitForSingleObject.call_args_list, [call(handle, 0)] * 3)
        kill.assert_not_called()

    def test_large_stdout_terminates_child_without_pipe_deadlock(self):
        with tempfile.TemporaryDirectory() as directory:
            pid_path = Path(directory) / "pid"
            started = time.monotonic()
            with self.assertRaises(ValueError):
                github_io._bounded_read(
                    child_command(pid_path, infinite=True), 64,
                    popen_factory=probe.RecordingPopen)
            self.assertLess(time.monotonic() - started, 5.0)
            process = probe.RecordingPopen.instances[-1]
            assert_dead(self, process)
            self.assertEqual(pid_path.read_text(), str(process.pid))

    def test_normal_child_is_waited_and_pipes_are_closed(self):
        with tempfile.TemporaryDirectory() as directory:
            pid_path = Path(directory) / "pid"
            raw = github_io._bounded_read(
                child_command(pid_path), 64, popen_factory=probe.RecordingPopen)
            process = probe.RecordingPopen.instances[-1]
            self.assertEqual(raw, b"ok")
            self.assertEqual(process.returncode, 0)
            self.assertTrue(process.stdout.closed)

    def test_exception_path_reaps_real_child_and_closes_pipes(self):
        with tempfile.TemporaryDirectory() as directory:
            pid_path = Path(directory) / "pid"

            with self.assertRaises(KeyboardInterrupt):
                github_io._bounded_read(
                    child_command(pid_path, infinite=True), 64,
                    popen_factory=probe.RaisingPopen)
            process = probe.RaisingPopen.instances[-1]
            self.assertIsNotNone(process.returncode)
            self.assertTrue(process.stdout.closed)
            assert_dead(self, process)


if __name__ == "__main__":
    unittest.main()
