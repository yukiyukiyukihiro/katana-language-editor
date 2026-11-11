"""Receipt-independent ownership and synchronous anchor handshake candidate."""

import argparse
import ctypes
from functools import wraps
import hashlib
import json
import os
from pathlib import Path
import signal
import stat
import subprocess
import sys
import time
import uuid

PS = ["/bin/ps", "-axo", "pid=,ppid=,pgid=,uid=,state=,lstart=,ucomm="]
KEYS = ("pid", "ppid", "pgid", "uid", "start", "kernel_start", "name")
RECORD_CAP = 65536
HELPER_SECONDS = 1.0
COMPLETION_SECONDS = 610.0


class HelperBudgetExceeded(RuntimeError):
    pass


def bounded(function):
    @wraps(function)
    def invoke(*args, **kwargs):
        def expired(*_):
            raise HelperBudgetExceeded("owned helper finite budget exhausted; pending, no additional signal authority")
        previous = signal.signal(signal.SIGALRM, expired)
        started = time.monotonic()
        # completionは元group内でackを待つ。watcherの1秒周期より短い予算で正常ackを失わせない。
        seconds = COMPLETION_SECONDS if function.__name__ == "complete" else HELPER_SECONDS
        old = signal.setitimer(signal.ITIMER_REAL, seconds)
        if old[0]:
            signal.setitimer(signal.ITIMER_REAL, min(old[0], seconds))
        try:
            return function(*args, **kwargs)
        finally:
            signal.setitimer(signal.ITIMER_REAL, 0)
            signal.signal(signal.SIGALRM, previous)
            if old[0]:
                signal.setitimer(signal.ITIMER_REAL, max(0.000001, old[0] - (time.monotonic() - started)), old[1])
    return invoke


def record_bytes(path):
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    try:
        info = os.fstat(fd)
        if not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid() or info.st_size > RECORD_CAP:
            raise ValueError("nonregular/foreign/oversized ownership record")
        chunks, size = [], 0
        while True:
            raw = os.read(fd, min(8192, RECORD_CAP + 1 - size))
            if not raw:
                return b"".join(chunks)
            chunks.append(raw)
            size += len(raw)
            if size > RECORD_CAP:
                raise ValueError("ownership record byte cap exceeded")
    finally:
        os.close(fd)


def unique_object(pairs):
    value = {}
    for key, item in pairs:
        if key in value:
            raise ValueError("duplicate ownership key")
        value[key] = item
    return value


def positive(value):
    return type(value) is int and value > 0


def valid_identity(value):
    return (isinstance(value, dict) and set(value) == set(KEYS)
            and all(positive(value[k]) for k in ("pid", "ppid", "pgid"))
            and type(value["uid"]) is int and value["uid"] == os.getuid()
            and isinstance(value["start"], str) and bool(value["start"])
            and isinstance(value["name"], str) and bool(value["name"])
            and isinstance(value["kernel_start"], list) and len(value["kernel_start"]) == 2
            and all(type(x) is int and x >= 0 for x in value["kernel_start"]))


def reject_constant(value):
    raise ValueError("nonfinite ownership JSON: " + value)


class BSDInfo(ctypes.Structure):
    # ローカルSDK sys/proc_info.h の proc_bsdinfo と同じ配置を使う。
    _fields_ = [(name, ctypes.c_uint32) for name in (
        "flags", "status", "xstatus", "pid", "ppid", "uid", "gid", "ruid",
        "rgid", "svuid", "svgid", "reserved")]
    _fields_ += [("comm", ctypes.c_char * 16), ("name", ctypes.c_char * 32)]
    _fields_ += [(name, ctypes.c_uint32) for name in (
        "nfiles", "pgid", "jobc", "tdev", "tpgid")]
    _fields_ += [("nice", ctypes.c_int32), ("sec", ctypes.c_uint64),
                 ("usec", ctypes.c_uint64)]


def kernel_identity(pid):
    if sys.platform != "darwin":
        raise ValueError("candidate requires macOS high-resolution process identity")
    lib = ctypes.CDLL("/usr/lib/libproc.dylib", use_errno=True)
    fn = lib.proc_pidinfo
    fn.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_uint64,
                   ctypes.c_void_p, ctypes.c_int]
    fn.restype = ctypes.c_int
    info = BSDInfo()
    size = ctypes.sizeof(info)
    if size != 136 or fn(pid, 3, 0, ctypes.byref(info), size) != size:
        raise ValueError("kernel start identity unavailable")
    if info.pid != pid or info.uid != os.getuid() or not info.sec:
        raise ValueError("kernel process ownership unknown")
    return info


def safe_output(output):
    output = Path(os.path.abspath(output))
    for path in (output, *output.parents):
        if path.is_symlink():
            raise ValueError("symlink ownership output forbidden")
    if not output.is_dir() or output.stat().st_uid != os.getuid():
        raise ValueError("ownership output missing or foreign")
    return output


def load(path):
    value = json.loads(record_bytes(path), object_pairs_hook=unique_object, parse_constant=reject_constant)
    if not isinstance(value, dict):
        raise ValueError("ownership record must be object")
    if path.name == "owned-bootstrap.json":
        if (value.get("schema") != "owned-bootstrap-v2"
                or not isinstance(value.get("nonce"), str) or len(value["nonce"]) != 32
                or not positive(value.get("observed_ns"))
                or not all(valid_identity(value.get(k)) for k in ("watcher", "timeout", "anchor"))):
            raise ValueError("invalid bootstrap types")
    elif path.name == "owned-completion.json":
        if (not isinstance(value.get("nonce"), str) or type(value.get("exit_code")) is not int
                or not positive(value.get("completed_ns")) or not valid_identity(value.get("helper"))):
            raise ValueError("invalid completion types")
    elif path.name == "owned-ack.json":
        if (value.get("state") != "release" or not isinstance(value.get("nonce"), str)
                or not isinstance(value.get("completion_sha256"), str)
                or not positive(value.get("ack_ns"))):
            raise ValueError("invalid ack types")
    return value


def publish(output, name, value):
    output = safe_output(output)
    temporary = output / (".owned-" + uuid.uuid4().hex + ".json")
    with temporary.open("x") as stream:
        json.dump(value, stream, sort_keys=True)
        stream.flush()
        os.fsync(stream.fileno())
    # 完全に書けた記録だけを公開し、既存のnonce/ackを上書きしない。
    os.link(temporary, output / name)


def fingerprint(path):
    return hashlib.sha256(record_bytes(path)).hexdigest()


def snapshot(output, label):
    observed = subprocess.run(PS, capture_output=True, check=True, timeout=0.5,
                              env={"PATH": "/usr/bin:/bin", "LC_ALL": "C", "TZ": "UTC"})
    raw = output / ("owned-ps-" + label + "-" + uuid.uuid4().hex + ".raw")
    raw.write_bytes(observed.stdout)
    rows = {}
    for line in observed.stdout.decode().splitlines():
        fields = line.split(None, 10)
        if len(fields) != 11:
            raise ValueError("incomplete ps row")
        pid, ppid, pgid, uid = map(int, fields[:4])
        if pid in rows:
            raise ValueError("duplicate ps PID")
        rows[pid] = dict(pid=pid, ppid=ppid, pgid=pgid, uid=uid,
                         state=fields[4], start=" ".join(fields[5:10]), name=fields[10].strip())
    return rows, str(raw)


def identity(row):
    info = kernel_identity(row["pid"])
    if (info.ppid, info.pgid, info.uid) != (row["ppid"], row["pgid"], row["uid"]):
        raise ValueError("ps/kernel topology changed")
    if row["state"].startswith("Z"):
        raise ValueError("dead identity")
    return {**{key: row[key] for key in KEYS if key != "kernel_start"},
            "kernel_start": [info.sec, info.usec]}


def authenticate(output, rows, require_group=True):
    claim = load(output / "owned-bootstrap.json")
    if claim["watcher"]["pid"] != os.getppid():
        raise ValueError("only original watcher child helper is authorized")
    for role in ("watcher", "timeout", "anchor") if require_group else ("watcher",):
        expected = claim[role]
        if identity(rows[expected["pid"]]) != expected:
            raise ValueError(role + " identity changed")
    w, t, a = (claim[key] for key in ("watcher", "timeout", "anchor"))
    if (t["ppid"] != w["pid"] or a["ppid"] != t["pid"]
            or t["pid"] != t["pgid"] or a["pgid"] != t["pgid"]
            or w["pgid"] == t["pgid"] or t["name"] != "gtimeout"
            or a["name"] != "bash"):
        raise ValueError("invalid fixed ownership chain")
    return claim


@bounded
def bootstrap(output, timeout_pid):
    if type(timeout_pid) is not int or timeout_pid <= 1:
        raise ValueError("invalid bootstrap timeout PID")
    until = time.monotonic() + 1
    while True:
        rows, raw = snapshot(output, "bootstrap")
        anchors = [r for r in rows.values() if r["ppid"] == timeout_pid and r["name"] == "bash"]
        if len(anchors) == 1:
            break
        if time.monotonic() >= until:
            raise ValueError("stage anchor not observed; pending original timeout")
        time.sleep(0.01)
    watcher = identity(rows[os.getppid()])
    timer = identity(rows[timeout_pid])
    anchor = identity(anchors[0])
    claim = dict(schema="owned-bootstrap-v2", nonce=uuid.uuid4().hex,
                 watcher=watcher, timeout=timer, anchor=anchor,
                 observed_ns=time.monotonic_ns(), process_snapshot=raw)
    # 公開前にも実親子関係を検査するため、同じ制約を明示する。
    if (timer["ppid"] != watcher["pid"] or timer["pid"] != timer["pgid"]
            or anchor["pgid"] != timer["pgid"] or watcher["pgid"] == timer["pgid"]
            or timer["name"] != "gtimeout"):
        raise ValueError("bootstrap ownership mismatch")
    publish(output, "owned-bootstrap.json", claim)


@bounded
def stop(output, interrupt=False):
    result = dict(state="pending", signal_sent=False, observed_ns=time.monotonic_ns())
    try:
        rows, raw = snapshot(output, "stop")
        claim = authenticate(output, rows)
        # 最後のカーネル照合後、固定した元timeout以外へは通知しない。
        if identity(rows[claim["timeout"]["pid"]]) != claim["timeout"]:
            raise ValueError("timeout changed before signal")
        os.kill(claim["timeout"]["pid"], signal.SIGINT if interrupt else signal.SIGTERM)
        result.update(state="signalled-awaiting-reap", signal_sent=True,
                      timeout_pid=claim["timeout"]["pid"], process_snapshot=raw)
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
        result["error"] = str(error)
    publish(output, "owned-stop-" + uuid.uuid4().hex + ".json", result)
    return 0 if result["signal_sent"] else 1


@bounded
def complete(output, code):
    # EXIT trapの同期子。signal失敗でもanchorを解放せず元timeoutの期限を守る。
    signal.signal(signal.SIGTERM, signal.SIG_IGN)
    signal.signal(signal.SIGINT, signal.SIG_IGN)
    bootstrap_deadline = time.monotonic() + HELPER_SECONDS
    while not (output / "owned-bootstrap.json").exists():
        if time.monotonic() >= bootstrap_deadline:
            raise HelperBudgetExceeded("bootstrap finite budget exhausted; pending, signal=false")
        time.sleep(0.01)
    claim = load(output / "owned-bootstrap.json")
    rows, raw = snapshot(output, "completion")
    own = identity(rows[os.getpid()])
    if (identity(rows[os.getppid()]) != claim["anchor"]
            or own["ppid"] != claim["anchor"]["pid"] or own["pgid"] != claim["timeout"]["pgid"]):
        raise ValueError("completion outside anchor")
    value = dict(nonce=claim["nonce"], exit_code=code, helper=own,
                 completed_ns=time.monotonic_ns(), process_snapshot=raw)
    publish(output, "owned-completion.json", value)
    checksum = fingerprint(output / "owned-completion.json")
    while True:
        if code == 0 and (output / "owned-ack.json").exists():
            ack = load(output / "owned-ack.json")
            if (ack["nonce"] != claim["nonce"] or ack["completion_sha256"] != checksum
                    or ack["ack_ns"] <= value["completed_ns"] or ack["state"] != "release"):
                raise ValueError("ack binding mismatch")
            publish(output, "owned-anchor-release.json", dict(exit_code=code, released_ns=time.monotonic_ns()))
            return 0
        time.sleep(0.01)


@bounded
def acknowledge(output):
    rows, raw = snapshot(output, "ack")
    claim = authenticate(output, rows)
    completion = load(output / "owned-completion.json")
    if completion["nonce"] != claim["nonce"] or completion["exit_code"] != 0:
        return 2
    helper = completion["helper"]
    if (helper["ppid"] != claim["anchor"]["pid"]
            or helper["pgid"] != claim["timeout"]["pgid"]
            or identity(rows[helper["pid"]]) != helper):
        raise ValueError("completion helper changed")
    allowed = {claim["timeout"]["pid"], claim["anchor"]["pid"], helper["pid"]}
    members = {pid for pid, row in rows.items() if row["pgid"] == claim["timeout"]["pgid"]}
    if members != allowed:
        publish(output, "owned-ack-rejected.json", dict(state="pending", members=sorted(members),
                expected=sorted(allowed), process_snapshot=raw))
        return 3
    publish(output, "owned-ack.json", dict(state="release", nonce=claim["nonce"],
            completion_sha256=fingerprint(output / "owned-completion.json"),
            ack_ns=time.monotonic_ns(), process_snapshot=raw))
    return 0


@bounded
def postflight(output):
    rows, raw = snapshot(output, "postflight")
    claim = authenticate(output, rows, require_group=False)
    members = [row for row in rows.values() if row["pgid"] == claim["timeout"]["pgid"]]
    publish(output, "owned-postflight-" + uuid.uuid4().hex + ".json",
            dict(state="pending" if members else "done", members=members, process_snapshot=raw,
                 observed_ns=time.monotonic_ns(), additional_kill_performed=False))
    return 1 if members else 0


def main(argv=None):
    parser = argparse.ArgumentParser()
    parser.add_argument("operation", choices=("bootstrap", "stop", "interrupt", "complete", "ack", "postflight"))
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--timeout-pid", type=int)
    parser.add_argument("--exit-code", type=int)
    args = parser.parse_args(argv)
    output = safe_output(args.output)
    if args.operation == "bootstrap":
        bootstrap(output, args.timeout_pid)
        return 0
    if args.operation in ("stop", "interrupt"):
        return stop(output, args.operation == "interrupt")
    if args.operation == "complete":
        return complete(output, args.exit_code)
    if args.operation == "ack":
        return acknowledge(output)
    return postflight(output)


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError, HelperBudgetExceeded) as error:
        print("owned operation pending: " + str(error), file=sys.stderr)
        raise SystemExit(1)
