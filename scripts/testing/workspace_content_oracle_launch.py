"""Deliver callable cancellation handlers at ownership-safe leaf checkpoints."""

import signal
import threading
from contextlib import ExitStack, contextmanager


@contextmanager
def defer_cancellation():
    """Main-thread-only guard yielding a checkpoint for the first pending signal.

    Supports callable SIGINT/SIGTERM/SIGALRM/SIGHUP/SIGBREAK handlers where
    available. SIG_DFL/SIG_IGN stay unchanged: terminating defaults, other
    signals and arbitrary asynchronous exceptions are not cancellation-safe.
    Checkpoints must follow ownership establishment or completed cleanup. Signals
    during cleanup stay deferred; an existing failure takes precedence at exit.
    The wait loop polls checkpoints: recording a signal must not acquire locks.
    This does not bound the OS process-creation call or promise hard wall time.
    """
    if threading.current_thread() is not threading.main_thread():
        raise ValueError("leaf launch requires the main thread for signal ownership")
    pending, handlers = [], {}

    def record(number, frame):
        if not pending:
            pending.append((handlers[number], number, frame))

    def checkpoint():
        if pending:
            handler, number, frame = pending.pop()
            handler(number, frame)

    with ExitStack() as restore:
        for name in ("SIGINT", "SIGTERM", "SIGALRM", "SIGHUP", "SIGBREAK"):
            number = getattr(signal, name, None)
            if number is None:
                continue
            handler = signal.getsignal(number)
            if callable(handler):
                handlers[number] = handler
                restore.callback(signal.signal, number, handler)
                signal.signal(number, record)
        failure = None
        try:
            yield checkpoint
        except BaseException as error:
            failure = error
            raise
        finally:
            try:
                restore.close()
            except BaseException:
                if failure is not None:
                    raise failure
                raise
            if failure is None:
                checkpoint()
