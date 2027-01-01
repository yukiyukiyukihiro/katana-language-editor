"""Candidate bridge: stop authority never depends on resource/source acceptance."""

import importlib.util
import os
from contextlib import contextmanager
from pathlib import Path
import signal
import time


@contextmanager
def budget():
    def expired(*_):
        raise RuntimeError("cleanup helper finite budget exhausted; pending, no additional signal authority")
    started = time.monotonic()
    previous = signal.signal(signal.SIGALRM, expired)
    old = signal.setitimer(signal.ITIMER_REAL, 1)
    if old[0]:
        signal.setitimer(signal.ITIMER_REAL, min(1, old[0]))
    try:
        yield
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)
        signal.signal(signal.SIGALRM, previous)
        if old[0]:
            signal.setitimer(signal.ITIMER_REAL, max(0.000001, old[0] - (time.monotonic() - started)), old[1])


def owned_controller(frame):
    frame = Path(frame)
    path = frame / "controller/owned_control.py"
    for parent in (path, *path.parents):
        if parent.is_symlink():
            raise ValueError("symlink ownership controller forbidden")
    spec = importlib.util.spec_from_file_location("kle_owned_controller", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module, module.safe_output(frame.parent)


def stop_owned(frame, interrupt=False):
    with budget():
        module, output = owned_controller(frame)
        return module.stop(output, interrupt)


def postflight(frame):
    with budget():
        module, output = owned_controller(frame)
        return module.postflight(output)


def group_state(rows, claim):
    watcher = rows[claim["watcher_pid"]]
    identity = {k: watcher[k] for k in ("start", "uid", "ppid", "pgid", "name")}
    if (watcher["pid"] != os.getppid() or watcher["uid"] != os.getuid()
            or claim["process_identities"][str(watcher["pid"])] != identity):
        raise ValueError("postflight watcher identity changed")
    members = [row for row in rows.values() if row["pgid"] == claim["owned_pgid"]]
    return {"state": "pending" if members else "done", "remaining_owned_group": members,
            "stop_authority": "existing-controller-timeout-only", "additional_kill_performed": False}
