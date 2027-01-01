"""Independently register only the ready GNU timeout child of the owned root."""

import os
import subprocess
import time

from workspace_content_oracle_producer.common import canonical, decode, remaining, write_json
from workspace_content_oracle_producer.identity import process_identity
from workspace_content_oracle_producer.ownership import observe_timer, validate_timer


def observe_stage(frame, controller_pid):
    ready_path = frame / "controller-channel.ready.json"
    if not ready_path.exists():
        return None
    deadline = float((frame / "deadline.stdout").read_text("ascii"))
    ready = decode(ready_path.read_bytes())
    controller = process_identity(controller_pid, deadline)
    actor = process_identity(ready["pid"], deadline)
    stage = process_identity(ready["pgid"], deadline)
    if (actor["pgid"] != stage["pid"] or stage["pgid"] != stage["pid"]
            or stage["ppid"] != controller_pid or controller["pgid"] == stage["pgid"]):
        raise ValueError("cannot register a distinct ready child stage")
    timer = observe_timer(stage["pid"], deadline)
    validate_timer(timer)
    record = dict(controller=controller, stage=stage, timer=timer)
    return record


def publish_observed_stage(frame, controller_pid):
    record = observe_stage(frame, controller_pid)
    if record is None:
        return None
    path = frame / "registered-stage.json"
    if path.exists():
        if decode(path.read_bytes()) != record:
            raise ValueError("stored stage record differs from fresh independent observation")
    else:
        write_json(path, record)
    return record


class StageAuthority:
    """Signal authority is constructed from an owned Popen, never JSON claims."""

    __slots__ = ("_root", "_encoded")

    def __init__(self, frame, process, owned_root):
        if not isinstance(process, subprocess.Popen) or process.poll() is not None:
            raise ValueError("registration requires the live owned root handle")
        deadline = float((frame / "deadline.stdout").read_text("ascii"))
        current_root = process_identity(process.pid, deadline)
        if current_root != owned_root or current_root["ppid"] != os.getpid():
            raise ValueError("root handle is not this supervisor's independently observed child")
        record = publish_observed_stage(frame, process.pid)
        if record is None:
            raise ValueError("ready stage is missing")
        timer = record["timer"]["identity"]
        stage = record["stage"]
        if (timer["pid"] != stage["pid"] or timer["pgid"] != stage["pgid"]
                or timer["started"] != stage["started"] or stage["pid"] != stage["pgid"]
                or stage["ppid"] != process.pid):
            raise ValueError("timer is not the exact independently owned root child")
        self._root, self._encoded = process, canonical(record)

    @property
    def record(self):
        return decode(self._encoded)


def register_stage(frame, process, owned_root):
    if not (frame / "controller-channel.ready.json").exists():
        return None
    return StageAuthority(frame, process, owned_root)


def observe_registered_group(authority, deadline):
    if not isinstance(authority, StageAuthority):
        raise ValueError("group observation requires in-memory owned stage authority")
    record = authority.record
    pgid = record["stage"]["pgid"]
    result = subprocess.run(["ps", "-axo", "pid=,pgid=,ucomm="], capture_output=True,
                            check=True, timeout=min(0.5, remaining(deadline)),
                            env=dict(os.environ, LC_ALL="C"))
    rows = [row for row in result.stdout.splitlines()
            if len(row.split(None, 2)) == 3 and int(row.split(None, 2)[1]) == pgid]
    return b"".join(row + b"\n" for row in rows)
