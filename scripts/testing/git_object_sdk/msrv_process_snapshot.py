"""Observe the existing watcher; never start a replacement resource watcher."""

from decimal import Decimal, ROUND_FLOOR
import os
from pathlib import Path
import re
import subprocess
import time
import uuid

from . import msrv_files as F

PROCESS_ARGV = ["/bin/ps", "-axo", "pid=,ppid=,pgid=,uid=,state=,lstart=,ucomm="]
NS = 10 ** 9


def seconds_ns(token):
    if not isinstance(token, str) or not re.fullmatch(r"(?:0|[1-9][0-9]*)(?:\.[0-9]+)?", token):
        raise ValueError("noncanonical monotonic seconds token")
    return int((Decimal(token) * NS).to_integral_value(rounding=ROUND_FLOOR))


def clocks(start, finish, now, budget=2 * NS):
    if (any(type(v) is not int for v in (start, finish, now))
            or not 0 <= start <= finish <= now or now - start > budget):
        raise ValueError("clock reversed/stale/unknown units")


def process_rows(raw):
    rows = {}
    for line in raw.decode("utf-8").splitlines():
        fields = line.split(None, 10)
        if len(fields) != 11 or any(not v.isdecimal() for v in fields[:4]):
            raise ValueError("malformed fixed ps row")
        pid, ppid, pgid, uid = map(int, fields[:4])
        start = " ".join(fields[5:10])
        if pid in rows or not re.fullmatch(r"[A-Z][a-z]{2} [A-Z][a-z]{2} \d{1,2} \d{2}:\d{2}:\d{2} \d{4}", start):
            raise ValueError("duplicate/unknown ps start identity")
        rows[pid] = {"pid": pid, "ppid": ppid, "pgid": pgid, "uid": uid,
                     "state": fields[4], "start": start, "name": fields[10].strip()}
    if not rows or len(rows) > 100000:
        raise ValueError("empty/oversized ps")
    return rows


def topology(rows, receipt, producer_pid=None):
    watcher, timeout, group = (receipt[k] for k in ("watcher_pid", "timeout_pid", "owned_pgid"))
    if any(type(v) is not int or v <= 1 for v in (watcher, timeout, group)) or group != timeout:
        raise ValueError("unknown watcher/timeout group")
    watch, timer = rows[watcher], rows[timeout]
    if (watch["name"] != "bash" or timer["name"] != "gtimeout" or timer["ppid"] != watcher
            or timer["pgid"] != group or watch["pgid"] == group):
        raise ValueError("watcher/timeout ownership mismatch")
    identities = receipt.get("process_identities")
    for row in (watch, timer):
        if row["uid"] != os.getuid() or row["state"][0] not in "RSIDU":
            raise ValueError("foreign/dead watcher/timeout")
        if identities is not None and identities.get(str(row["pid"])) != {
                k: row[k] for k in ("start", "uid", "ppid", "pgid", "name")}:
            raise ValueError("watcher/timeout PID reused")
    required = {watcher, timeout}
    if producer_pid is not None:
        seen, cursor = set(), producer_pid
        while cursor != watcher:
            if cursor in seen or len(seen) >= 128:
                raise ValueError("cyclic producer ancestry")
            seen.add(cursor)
            row = rows[cursor]
            if row["uid"] != os.getuid() or row["pgid"] != group or row["state"][0] not in "RSIDU":
                raise ValueError("producer escapes live timeout group")
            cursor = row["ppid"]
        if timeout not in seen:
            raise ValueError("timeout not producer ancestor")
        required.update(seen)
    return required


def live_topology(rows, receipt, producer_pid=None):
    for pid in topology(rows, receipt, producer_pid):
        os.kill(pid, 0)
        if os.getpgid(pid) != rows[pid]["pgid"]:
            raise ValueError("kernel process group mismatch")


def capture_ps(directory, deadline_ns):
    """checkpoint を呼ばない有限 raw capture で再帰を避ける。"""
    before_mono, before_wall = time.monotonic_ns(), time.time_ns()
    if before_mono >= deadline_ns:
        raise ValueError("original deadline expired before ps")
    group = os.getpgrp()
    directory.mkdir(mode=0o700)
    with (directory / "stdout.raw").open("xb") as stdout, (directory / "stderr.raw").open("xb") as stderr:
        result = subprocess.run(PROCESS_ARGV, stdin=subprocess.DEVNULL, stdout=stdout, stderr=stderr,
                                env={"PATH": "/usr/bin:/bin", "LANG": "C", "LC_ALL": "C", "TZ": "UTC"},
                                timeout=min(2, (deadline_ns - before_mono) / NS), check=False,
                                start_new_session=False)
    finish_mono, finish_wall = time.monotonic_ns(), time.time_ns()
    clocks(before_mono, finish_mono, time.monotonic_ns())
    clocks(before_wall, finish_wall, time.time_ns())
    if finish_mono >= deadline_ns or os.getpgrp() != group or result.returncode != 0:
        raise ValueError("ps failed/deadline/owned group changed")
    receipt = {"argv": PROCESS_ARGV, "exit_code": result.returncode, "completed": True,
               "started_ns": before_wall, "finished_ns": finish_wall,
               "started_monotonic_ns": before_mono, "finished_monotonic_ns": finish_mono,
               "stdout": F.descriptor(directory / "stdout.raw"),
               "stderr": F.descriptor(directory / "stderr.raw")}
    return F.dump(directory / "process.json", receipt), process_rows(F.read(directory / "stdout.raw"))


def atomic_index(directory, name, value):
    temporary = directory / ("." + name + "-" + uuid.uuid4().hex)
    F.dump(temporary, value)
    target = directory / name
    if target.is_symlink():
        raise ValueError("symlink resource index")
    os.replace(temporary, target)
    fd = os.open(directory, os.O_RDONLY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)
