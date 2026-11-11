"""Observe only recorded owners; never signal or claim generic tree ownership."""

import os
import subprocess

from .common import remaining
from .platforms import require_controller_platform


def process_identity(pid, deadline):
    require_controller_platform()
    if type(pid) is not int or pid <= 1:
        raise ValueError("invalid owner PID")
    result = subprocess.run(
        ["ps", "-o", "pid=,ppid=,pgid=,lstart=", "-p", str(pid)],
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True,
        timeout=min(0.5, remaining(deadline)), env=dict(os.environ, LC_ALL="C"))
    parts = result.stdout.decode("ascii", "strict").strip().split(None, 3)
    if len(parts) != 4 or int(parts[0]) != pid:
        raise ValueError("owner identity observation failed")
    return dict(pid=int(parts[0]), ppid=int(parts[1]), pgid=int(parts[2]),
                started=parts[3])


def verify_lineage(context, identities):
    deadline = context["deadline_monotonic"]
    controller = process_identity(context["controller_pid"], deadline)
    stage = process_identity(context["stage_pgid"], deadline)
    if (identities.get("controller") != controller or identities.get("stage") != stage):
        raise ValueError("owner identity changed or PID was reused")
    if (stage["pgid"] != stage["pid"] or stage["ppid"] != controller["pid"]
            or controller["pgid"] == stage["pgid"]
            or os.getpgrp() != stage["pgid"]):
        raise ValueError("producer is outside the recorded stage group")
    pid = os.getpid()
    for _ in range(16):
        record = process_identity(pid, deadline)
        if record["pgid"] != stage["pgid"]:
            break
        if record["pid"] == stage["pid"]:
            return
        pid = record["ppid"]
    raise ValueError("cannot establish producer ancestry to stage owner")
