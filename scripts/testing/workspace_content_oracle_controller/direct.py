"""Cancellation-safe root ownership with narrowly registered-stage recovery."""

import os
import select
import signal
import subprocess
import time

from workspace_content_oracle_launch import defer_cancellation
from workspace_content_oracle_producer.common import write_json
from workspace_content_oracle_producer.ownership import observe_timer, validate_timer
from workspace_content_oracle_producer.identity import process_identity
from workspace_content_oracle_producer.platforms import require_controller_platform

from .registry import StageAuthority, observe_registered_group, register_stage


def recover_registered(frame, authority, deadline):
    if not isinstance(authority, StageAuthority):
        return dict(cleanup_complete=False, reason="stage was not independently registered")
    record = authority.record
    original = record["timer"]
    validate_timer(original)
    try:
        current = observe_timer(record["stage"]["pid"], deadline)
        if (any(current["identity"][key] != original["identity"][key]
                for key in ("pid", "pgid", "started"))
                or current["args"] != original["args"] or current["comm"] != original["comm"]):
            return dict(cleanup_complete=False, reason="timer identity changed; no signal sent")
        os.kill(current["identity"]["pid"], signal.SIGTERM)
    except subprocess.CalledProcessError:
        pass
    while time.monotonic() < deadline:
        rows = observe_registered_group(authority, deadline)
        with (frame / "registered-group-recovery.log").open("ab") as output:
            output.write(rows or b"observed registered group empty\n")
        if not rows:
            return dict(cleanup_complete=True, scope="registered stage PGID only")
        signal_pause = min(1, max(0, deadline - time.monotonic()))
        select.select([], [], [], signal_pause)
    return dict(cleanup_complete=False, reason="registered group remains at recovery deadline")


def wait_owned_root(command, root, frame):
    require_controller_platform()
    original = signal.getsignal(signal.SIGTERM)
    def cancel(number, stack):
        raise InterruptedError("owned controller cancellation")
    signal.signal(signal.SIGTERM, cancel)
    try:
        return _wait_owned_root(command, root, frame)
    finally:
        signal.signal(signal.SIGTERM, original)


def _wait_owned_root(command, root, frame):
    process, record, interrupted, owned_root = None, None, False, None
    deadline = time.monotonic() + 600
    with (frame / "controller.xtrace").open("xb") as trace:
        try:
            with defer_cancellation() as checkpoint:
                process = subprocess.Popen(command, cwd=root, stderr=trace, close_fds=True)
                early_exit = False
                try:
                    owned_root = process_identity(process.pid, deadline)
                except subprocess.CalledProcessError as observation_error:
                    try:
                        code = process.wait(timeout=0.5)
                    except subprocess.TimeoutExpired:
                        raise observation_error
                    early_exit = True
                if owned_root is not None:
                    write_json(frame / "controller-owned-root.json", owned_root)
                checkpoint()
                while not early_exit:
                    checkpoint()
                    try:
                        code = process.wait(timeout=min(1, max(0.001, deadline - time.monotonic())))
                        break
                    except subprocess.TimeoutExpired:
                        if time.monotonic() >= deadline:
                            raise TimeoutError("owned controller deadline exceeded")
                        if record is None:
                            record = register_stage(frame, process, owned_root)
                            if record is not None:
                                write_json(frame / "supervisor-stage-authority.json", record.record)
        except BaseException as error:
            interrupted = True
            if process is None:
                raise
            handlers = {number: signal.signal(number, signal.SIG_IGN)
                        for number in (signal.SIGINT, signal.SIGTERM)}
            try:
                if process.poll() is None:
                    process.terminate()
                try:
                    code = process.wait(timeout=11)
                except subprocess.TimeoutExpired:
                    process.kill()
                    code = process.wait(timeout=1)
                write_json(frame / "controller-interruption.json", dict(error=repr(error)))
            finally:
                for number, handler in handlers.items():
                    signal.signal(number, handler)
    if interrupted:
        try:
            recovery = recover_registered(frame, record, deadline + 11)
        except Exception as error:
            recovery = dict(cleanup_complete=False, reason=repr(error))
    else:
        recovery = dict(cleanup_complete=False, reason="no registered stage")
        if record is not None:
            rows = observe_registered_group(record, deadline + 11)
            recovery = dict(cleanup_complete=not rows, scope="registered stage PGID only")
    write_json(frame / "controller-observed-exit.json", dict(
        controller_pid=process.pid, observed_returncode=code, supervision_interrupted=interrupted,
        recovery=recovery, release_evidence=False))
    return code, interrupted, recovery
