"""Stream/deadline/ownership checks for childless oracle binaries, not a tree guard."""

import sys
import subprocess
import threading
import time
from collections.abc import Sequence

from workspace_content_oracle_launch import defer_cancellation


class LeafProcessError(RuntimeError):
    """Transport or cleanup failed; this is never a successful oracle result."""

    cleanup_complete = True


class LeafCleanupError(LeafProcessError):
    """Retain tempFS and recover these owners when cleanup_complete is False."""

    def __init__(self, primary, failures, process, threads, complete):
        super().__init__(f"{primary!r}; cleanup failed: {'; '.join(failures)}")
        self.cleanup_complete = complete
        self.primary_error, self.failures = primary, tuple(failures)
        self.process, self.threads = process, tuple(threads.values())
        self.retained_workspace = None


def _validate(command, request, deadline, limits):
    if (not isinstance(command, Sequence) or isinstance(command, (str, bytes))
            or not command or any(not isinstance(arg, str) or "\0" in arg
                                  for arg in command) or not command[0]):
        raise ValueError("command must be a nonempty sequence of NUL-free strings")
    if not isinstance(request, bytes) or len(request) > 512 * 1024:
        raise ValueError("stdin request must be bytes of at most 512 KiB")
    if any(type(limit) is not int or limit <= 0 for limit in limits):
        raise ValueError("stdout/stderr limits must be positive integers")
    if (type(deadline) not in (int, float)
            or not -sys.float_info.max <= deadline <= sys.float_info.max):
        raise ValueError("deadline must be a finite absolute monotonic time")
    if deadline <= time.monotonic():
        raise TimeoutError("leaf deadline expired before launch")


def _read(pipe, output, limit, label, stop):
    while not stop.is_set():
        chunk = pipe.read(4096)
        if not chunk:
            return
        if len(output) + len(chunk) > limit:
            raise LeafProcessError(f"{label} overflow: limit {limit} bytes")
        output.extend(chunk)


def _write(pipe, request, stop):
    pending = memoryview(request)
    while pending and not stop.is_set():
        count = pipe.write(pending[:4096])
        if not count:
            raise OSError("stdin write made no progress")
        pending = pending[count:]


def _cleanup(process, threads, stop, primary=None, close_failures=()):
    stop.set()
    failures = []
    try:
        if process.poll() is None:
            process.terminate()
    except BaseException as error:
        failures.append(f"terminate: {error!r}")
    try:
        process.wait(timeout=1)
    except subprocess.TimeoutExpired:
        pass
    except BaseException as error:
        failures.append(f"wait: {error!r}")
    if process.returncode is None:
        try:
            process.kill()
            process.wait(timeout=1)
        except BaseException as error:
            failures.append(f"kill/wait: {error!r}")
    deadline = time.monotonic() + 1
    for thread in threads.values():
        if thread.ident is not None:
            try:
                thread.join(max(0, deadline - time.monotonic()))
                if thread.is_alive():
                    failures.append(f"thread did not join: {thread.name}")
            except BaseException as error:
                failures.append(f"join {thread.name}: {error!r}")
    for label in ("stdin", "stdout", "stderr"):
        thread = threads.get(label)
        if thread is None or thread.ident is None:
            try:
                getattr(process, label).close()
            except BaseException as error:
                failures.append(f"close {label}: {error!r}")
    complete = (process.returncode is not None
                and all(not thread.is_alive() for thread in threads.values())
                and all(getattr(process, label).closed
                        for label in ("stdin", "stdout", "stderr")))
    failures.extend(close_failures)
    if not complete:
        failures.append("process/worker/pipe ownership remains incomplete")
    if failures:
        raise LeafCleanupError(primary, failures, process, threads, complete) from primary


def run_leaf(command: Sequence[str], request: bytes,
             absolute_monotonic_deadline: float, stdout_limit=8 * 1024 * 1024,
             stderr_limit=64 * 1024) -> subprocess.CompletedProcess:
    """Return raw bytes and exit code (including nonzero); raise on transport error.

    Caller supplies min(case start + 30, run start + 600). OS launch is not
    interruptibly timed; cleanup grace is outside that deadline. Main thread only;
    defer_cancellation documents supported signals. Binaries must not spawn children.
    A started worker alone closes its pipe. LeafCleanupError.cleanup_complete=False
    requires retaining tempFS and recovering its process/threads, not declaring
    ownership released. Recovered timeout/cancellation is reraised after cleanup.
    This helper does not replace the generic Linux guard.
    """
    _validate(command, request, absolute_monotonic_deadline,
              (stdout_limit, stderr_limit))
    command = tuple(command)
    output, diagnostics = bytearray(), bytearray()
    wake, stop = threading.Event(), threading.Event()
    lock, failures, completed, threads = threading.Lock(), [], set(), {}
    close_failures = []

    def worker(label, operation, pipe=None):
        try:
            operation()
        except BaseException as error:
            with lock:
                failures.append(f"{label}: {error!r}")
            wake.set()
        finally:
            if pipe is not None:
                try:
                    pipe.close()
                except BaseException as error:
                    with lock:
                        close_failures.append(f"{label} close: {error!r}")
            with lock:
                completed.add(label)
            wake.set()

    with defer_cancellation() as checkpoint:
        primary, process = None, None
        try:
            try:
                process = subprocess.Popen(command, stdin=subprocess.PIPE,
                                           stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                           shell=False, bufsize=0)
            except OSError as error:
                raise LeafProcessError(f"leaf launch failed: {error}") from error
            jobs = [
                ("stdout", lambda: _read(process.stdout, output, stdout_limit, "stdout", stop),
                 process.stdout),
                ("stderr", lambda: _read(process.stderr, diagnostics, stderr_limit, "stderr", stop),
                 process.stderr),
                ("stdin", lambda: _write(process.stdin, request, stop), process.stdin),
                ("wait", process.wait, None),
            ]
            threads = {job[0]: threading.Thread(target=worker, args=job, daemon=True,
                                               name=f"oracle-leaf-{process.pid}-{job[0]}")
                       for job in jobs}
            for thread in threads.values():
                thread.start()
            while True:
                checkpoint()
                wake.clear()
                with lock:
                    if failures or close_failures:
                        raise LeafProcessError("; ".join(failures + close_failures))
                    finished = len(completed) == len(jobs)
                remaining = absolute_monotonic_deadline - time.monotonic()
                if remaining <= 0:
                    raise TimeoutError("leaf deadline exceeded (stdin/stdout/stderr/wait)")
                if finished:
                    break
                wake.wait(min(remaining, 0.05))
        except BaseException as error:
            primary = error
        if process is None:
            raise primary
        _cleanup(process, threads, stop, primary, close_failures)
        try:
            checkpoint()
        except BaseException as error:
            raise LeafCleanupError(primary, [f"cleanup cancellation: {error!r}"],
                                   process, threads, True) from primary
        if primary is not None:
            raise primary
        return subprocess.CompletedProcess(command, process.returncode,
                                           bytes(output), bytes(diagnostics))
