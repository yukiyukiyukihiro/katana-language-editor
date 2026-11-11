"""Bounded raw observation helpers; no acceptance decisions."""

import hashlib
import json
import math
import os
from pathlib import Path
import stat
import subprocess
import time

RAW_CAP = 128 * 1024 * 1024
JSON_CAP = 16 * 1024 * 1024
FILE_COUNT_CAP = 100000


def _raise_walk_error(error):
    raise error


def safe_path(value, directory=False):
    path = Path(value)
    if (isinstance(value, str) and value != str(path) or
            not path.is_absolute() or str(path) != str(path.resolve())):
        raise ValueError("noncanonical absolute path")
    if any(item.is_symlink() for item in (path, *path.parents)):
        raise ValueError("symlink path")
    mode = path.stat().st_mode
    if not (stat.S_ISDIR(mode) if directory else stat.S_ISREG(mode)):
        raise ValueError("not a regular input")
    return path


def sha(path):
    checksum = hashlib.sha256()
    with safe_path(path).open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            checksum.update(block)
    return checksum.hexdigest()


def descriptor(path, cap=RAW_CAP):
    path = safe_path(path)
    size = path.stat().st_size
    result = {"path": str(path), "sha256": sha(path)}
    if size > cap:
        raise ValueError("post-capture byte cap exceeded")
    return result


def _pairs(items):
    result = {}
    for key, value in items:
        if key in result:
            raise ValueError("duplicate JSON key")
        result[key] = value
    return result


def _constant(value):
    raise ValueError("nonfinite JSON number")


def _float(value):
    number = float(value)
    if not math.isfinite(number):
        raise ValueError("nonfinite JSON number")
    return number


def loads(value):
    if len(value) > JSON_CAP:
        raise ValueError("JSON byte cap exceeded")
    if isinstance(value, bytes):
        value = value.decode("utf-8", errors="strict")
    if len(value.encode("utf-8")) > JSON_CAP:
        raise ValueError("JSON byte cap exceeded")
    return json.loads(value, object_pairs_hook=_pairs, parse_constant=_constant, parse_float=_float)


def canonical_sha(value):
    raw = json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()
    return hashlib.sha256(raw).hexdigest()


def exclusive_json(path, value):
    raw = json.dumps(value, sort_keys=True, indent=2, allow_nan=False).encode() + b"\n"
    if len(raw) > RAW_CAP:
        raise ValueError("receipt byte cap exceeded")
    with _exclusive(path) as stream:
        stream.write(raw)


def _exclusive(path):
    path = Path(path)
    safe_path(path.parent, directory=True)
    flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW
    return os.fdopen(os.open(path, flags, 0o600), "wb")


def tree_files(root):
    root = safe_path(root, directory=True)
    result = {}
    for directory, directories, files in os.walk(root, followlinks=False, onerror=_raise_walk_error):
        for name in directories:
            safe_path(Path(directory) / name, directory=True)
        for name in files:
            path = safe_path(Path(directory) / name)
            result[str(path)] = sha(path)
            if len(result) > FILE_COUNT_CAP:
                raise ValueError("file inventory count cap exceeded")
    return result


def _capture_process(argv, env, cwd, destination, checkpoint):
    """内部専用。実行中の資源監視と所有停止は既存outer guardが保持する。"""
    destination = safe_path(destination, directory=True)
    safe_path(cwd, directory=True)
    checkpoint("before-spawn")
    started = time.time_ns()
    # PIPEを使わず、親guardと同じprocess groupで直接fileへ保存する。
    with _exclusive(destination / "stdout.raw") as stdout:
        with _exclusive(destination / "stderr.raw") as stderr:
            with subprocess.Popen(argv, cwd=cwd, env=env, stdin=subprocess.DEVNULL,
                                  stdout=stdout, stderr=stderr, close_fds=True,
                                  start_new_session=False) as process:
                pgid = None
                try:
                    pgid = os.getpgid(process.pid)
                    if pgid != os.getpgrp():
                        raise ValueError("child escaped inherited process group")
                    checkpoint("spawned")
                    exit_code = process.wait()
                except BaseException as error:
                    process.kill()
                    exit_code = process.wait()
                    failure = {"argv": list(argv), "env": dict(env), "cwd": str(cwd),
                               "pid": process.pid, "pgid": pgid, "exit_code": exit_code,
                               "completed": False, "state": "failed", "reap_scope": "direct-child",
                               "failure_code": "spawned-checkpoint-failed",
                               "exception_type": type(error).__name__, "started_ns": started,
                               "finished_ns": time.time_ns(),
                               "stdout": {"path": str(destination / "stdout.raw"),
                                          "sha256": sha(destination / "stdout.raw")},
                               "stderr": {"path": str(destination / "stderr.raw"),
                                          "sha256": sha(destination / "stderr.raw")}}
                    exclusive_json(destination / "process.json", failure)
                    raise
    result = {"argv": list(argv), "env": dict(env), "cwd": str(cwd),
              "pid": process.pid, "pgid": pgid, "exit_code": exit_code,
              "completed": True, "started_ns": started, "finished_ns": time.time_ns(),
              "stdout": {"path": str(destination / "stdout.raw"), "sha256": sha(destination / "stdout.raw")},
              "stderr": {"path": str(destination / "stderr.raw"), "sha256": sha(destination / "stderr.raw")}}
    # 非0やcap超過でも、OSから回収した実exitとraw hashを先に保存する。
    exclusive_json(destination / "process.json", result)
    checkpoint("after-reap")
    descriptor(destination / "stdout.raw")
    descriptor(destination / "stderr.raw")
    return result


def _capture_resolver_process(role, checkpoint):
    """resolver内部の固定6role専用。停止は旧owned helperの元timeoutだけに委ねる。"""
    import sys
    guard = sys.modules['_kle_dependency_resolver_guard']
    guard.require(role in guard.ROLES, 'unknown fixed resolver role')
    destination = safe_path(guard.FRAME / role, directory=True)
    cwd = safe_path(guard.ROOT, directory=True)
    argv, env = guard.fixed_commands()[role], guard.fixed_env(role in ('update', 'fetch'))
    checkpoint('before-spawn')
    started = time.time_ns()
    pgid = None
    # Popen context managerの暗黙waitに依存せず、例外でも元timeoutのgraceを維持する。
    with _exclusive(destination / 'stdout.raw') as stdout, _exclusive(destination / 'stderr.raw') as stderr:
        process = subprocess.Popen(argv, cwd=cwd, env=env, stdin=subprocess.DEVNULL,
                                   stdout=stdout, stderr=stderr, close_fds=True,
                                   start_new_session=False)
        try:
            pgid = os.getpgid(process.pid)
            if pgid != os.getpgrp():
                raise ValueError('child escaped inherited process group')
            checkpoint('spawned')
            exit_code = process.wait()
            if role == 'update':
                guard.update_wait_boundary(exit_code)
            stdout.flush()
            stderr.flush()
            result = dict(argv=list(argv), env=dict(env), cwd=str(cwd), pid=process.pid, pgid=pgid,
                          exit_code=exit_code, completed=True, started_ns=started, finished_ns=time.time_ns(),
                          stdout={'path': str(destination / 'stdout.raw'), 'sha256': sha(destination / 'stdout.raw')},
                          stderr={'path': str(destination / 'stderr.raw'), 'sha256': sha(destination / 'stderr.raw')})
            exclusive_json(destination / 'process.json', result)
            checkpoint('after-reap')
            descriptor(destination / 'stdout.raw')
            descriptor(destination / 'stderr.raw')
            return result
        except BaseException as error:
            # 子PID/PGIDへはsignalしない。停止確認不能でも元600+10期限を延ばさない。
            stop_result = None
            stop_error = None
            try:
                stop_result = guard.request_capture_stop()
            except BaseException as stop_failure:
                stop_error = type(stop_failure).__name__
            reap_error = None
            try:
                exit_code = process.wait()
            except BaseException as reap_failure:
                exit_code = None
                reap_error = type(reap_failure).__name__
            failure = dict(argv=list(argv), env=dict(env), cwd=str(cwd), pid=process.pid,
                           pgid=pgid, exit_code=exit_code, completed=False, state='failed',
                           reap_scope='direct-child-only-watcher-must-reap-owned-group',
                           failure_code='resolver-capture-exception', exception_type=type(error).__name__,
                           stop_authority='original-owned-timeout-only', stop_result=stop_result,
                           stop_error=stop_error, reap_error=reap_error,
                           started_ns=started, finished_ns=time.time_ns(),
                           stdout={'path': str(destination / 'stdout.raw'), 'sha256': sha(destination / 'stdout.raw')},
                           stderr={'path': str(destination / 'stderr.raw'), 'sha256': sha(destination / 'stderr.raw')})
            failure_path = destination / ('capture-exception.json' if (destination / 'process.json').exists()
                                          else 'process.json')
            exclusive_json(failure_path, failure)
            raise


def read_observation(receipt, cap=JSON_CAP):
    if receipt["exit_code"] != 0 or receipt["completed"] is not True:
        raise ValueError("observation process failed")
    path = safe_path(receipt["stdout"]["path"])
    descriptor(path, cap)
    if sha(path) != receipt["stdout"]["sha256"]:
        raise ValueError("raw observation changed")
    return path.read_text(encoding="utf-8", errors="strict")


def process_freshness(receipt, now):
    start, end = receipt.get("started_ns"), receipt.get("finished_ns")
    if (type(start) is not int or type(end) is not int or type(now) is not int or
            not 0 <= start <= end <= now or now - start > 2 * 10 ** 9 or
            now - end > 2 * 10 ** 9 or end - start > 2 * 10 ** 9):
        raise ValueError("stale/reversed process-facts receipt")


def receipt_files(value, root):
    files = {}
    def visit(item, depth):
        if depth > 32:
            raise ValueError("receipt nesting cap exceeded")
        if isinstance(item, dict):
            if "path" in item or "sha256" in item:
                if "path" not in item or "sha256" not in item:
                    raise ValueError("partial receipt descriptor")
                path = safe_path(item["path"])
                if not path.is_relative_to(root) or descriptor(path)["sha256"] != item["sha256"]:
                    raise ValueError("receipt escaped current output or changed")
                files[str(path)] = item["sha256"]
            for nested in item.values():
                visit(nested, depth + 1)
        elif isinstance(item, list):
            for nested in item:
                visit(nested, depth + 1)
    visit(value, 0)
    return files


def receipt_closure(value, root):
    files = receipt_files(value, root)
    pending, visited = list(files), set()
    while pending:
        path = pending.pop()
        if path in visited:
            continue
        visited.add(path)
        if len(visited) > FILE_COUNT_CAP:
            raise ValueError("receipt graph count cap exceeded")
        if Path(path).suffix != ".json":
            continue
        descriptor(path, JSON_CAP)
        nested = receipt_files(loads(Path(path).read_bytes()), root)
        for name, digest in nested.items():
            if name in files and files[name] != digest:
                raise ValueError("receipt graph contains conflicting immutable descriptor")
            files[name] = digest
            if name not in visited:
                pending.append(name)
    return files
