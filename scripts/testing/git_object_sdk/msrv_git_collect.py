"""Fixed offline cat-file collection; a receipt is not an authentication verdict."""

import os
from pathlib import Path
import re
import selectors
import subprocess
import time

from . import msrv_files as F

GIT = Path("/Library/Developer/CommandLineTools/usr/bin/git")
GIT_SHA256 = "5c5d6527325adcf024e229a9eb540cc0bdd21e1e23ce8f125cf3d8b3704e2659"
OBJECT_CAP, STDERR_CAP, TOTAL_CAP, OBJECT_COUNT = 4 * 1024 * 1024, 64 * 1024, 64 * 1024 * 1024, 4096
ENV = {"PATH": "/usr/bin:/bin", "LANG": "C", "LC_ALL": "C", "HOME": "/dev/null",
       "XDG_CONFIG_HOME": "/dev/null", "GIT_OPTIONAL_LOCKS": "0", "GIT_NO_LAZY_FETCH": "1",
       "GIT_NO_REPLACE_OBJECTS": "1", "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_SYSTEM": "/dev/null",
       "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_COUNT": "1", "GIT_CONFIG_KEY_0": "protocol.allow",
       "GIT_CONFIG_VALUE_0": "never", "GIT_PAGER": "", "PAGER": "", "GIT_TERMINAL_PROMPT": "0"}
VIEW_CONFIG = b"[core]\nrepositoryformatversion = 0\nbare = true\n"


class Pending(ValueError):
    def __init__(self, kind, detail):
        self.kind = kind
        super().__init__(detail)


def identity(binary):
    info = F.safe(binary).stat()
    return {"device": info.st_dev, "inode": info.st_ino, "size": info.st_size,
            "mtime_ns": info.st_mtime_ns, "ctime_ns": info.st_ctime_ns, "mode": info.st_mode}


def capture(binary, gitdir, kind, oid, directory, deadline_ns, *, object_directory=None):
    if kind not in ("commit", "tree") or not re.fullmatch(r"[0-9a-f]{40}", oid):
        raise ValueError("fixed cat-file input required")
    if time.monotonic_ns() >= deadline_ns:
        raise Pending("deadline", "original collection deadline expired before spawn")
    if object_directory is None:
        raise ValueError("explicit object directory required")
    gitdir, object_directory = F.safe(gitdir, directory=True), F.safe(object_directory, directory=True)
    directory.mkdir()
    argv = [str(binary), "--git-dir=" + str(gitdir), "cat-file", kind, oid]
    started, wall_started = time.monotonic_ns(), time.time_ns()
    process = None; failure = None; code = None; descriptors = {}; counts = {"stdout": 0, "stderr": 0}
    flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW
    with os.fdopen(os.open(directory / "stdout", flags, 0o600), "wb") as stdout, \
            os.fdopen(os.open(directory / "stderr", flags, 0o600), "wb") as stderr, \
            selectors.DefaultSelector() as selector:
        try:
            remaining = (deadline_ns - time.monotonic_ns()) / 1e9
            if remaining <= 0:
                raise Pending("deadline", "original deadline expired")
            process = subprocess.Popen(argv, cwd=gitdir, env={**ENV, "GIT_OBJECT_DIRECTORY": str(object_directory)},
                                       stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                       shell=False, close_fds=True)
            for pipe, name, stream, cap in ((process.stdout, "stdout", stdout, OBJECT_CAP),
                                            (process.stderr, "stderr", stderr, STDERR_CAP)):
                os.set_blocking(pipe.fileno(), False); selector.register(pipe, selectors.EVENT_READ, (name, stream, cap))
            while selector.get_map():
                remaining = (deadline_ns - time.monotonic_ns()) / 1e9
                if remaining <= 0:
                    raise Pending("deadline", "original deadline expired during capture")
                for key, _ in selector.select(remaining):
                    name, stream, cap = key.data
                    raw = os.read(key.fd, min(65536, cap - counts[name] + 1))
                    if not raw:
                        selector.unregister(key.fileobj); key.fileobj.close(); continue
                    available = cap - counts[name]; stream.write(raw[:available]); counts[name] += min(len(raw), available)
                    if len(raw) > available:
                        raise Pending("byte_cap", "bounded raw capture exceeded")
            remaining = (deadline_ns - time.monotonic_ns()) / 1e9
            if remaining <= 0:
                raise Pending("deadline", "original deadline expired before reap")
            code = process.wait(timeout=remaining)
        except (OSError, subprocess.SubprocessError, Pending) as error:
            failure = {"type": type(error).__name__, "message": str(error), "kind": getattr(error, "kind", "probe_failure")}
        finally:
            if process is not None:
                if process.poll() is None: process.kill()
                code = process.wait()
                for pipe in (process.stdout, process.stderr):
                    if pipe is not None and not pipe.closed: pipe.close()
            for stream in (stdout, stderr): stream.flush(); os.fsync(stream.fileno())
    finished = time.monotonic_ns()
    for name in counts: descriptors[name] = F.descriptor(directory / name)
    row = {"argv": argv, "cwd": str(gitdir), "object_directory": str(object_directory), "input_oid": oid, "kind": kind,
           "deadline_ns": deadline_ns, "started_ns": started, "finished_ns": finished, "wall_started_ns": wall_started,
           "wall_finished_ns": time.time_ns(), "exit_code": code, "exception": failure,
           "completed": failure is None and code == 0 and finished <= deadline_ns, **descriptors}
    F.dump(directory / "command.json", row)
    if not row["completed"]:
        raise Pending(failure["kind"] if failure else "object_unavailable", "cat-file incomplete; raw command receipt retained")
    return F.receipt(descriptors["stdout"])


def _collect(frame, metadata, lock, deadline_ns, binary, expected_hash, *, _alias=False):
    from .msrv_git_collect_run import collect
    return collect(frame, metadata, lock, deadline_ns, binary, expected_hash, alias=_alias)


def collect_and_source_map(frame, metadata, lock, deadline_ns):
    result = _collect(frame, metadata, lock, deadline_ns, GIT, GIT_SHA256)
    from .msrv_git_verify import revalidate_and_source_map
    if result != revalidate_and_source_map(frame, metadata, lock):
        raise ValueError("initial/revalidation complete domain differs")
    return result


def collect_fixture(frame, metadata, lock, deadline_ns, *, fixture_scope, binary, expected_hash):
    scope = F.safe(fixture_scope, directory=True)
    if not F.safe(frame, directory=True).is_relative_to(scope) or any(
            not F.safe(Path(p["manifest_path"])).is_relative_to(scope) for p in metadata["packages"]):
        raise ValueError("fixture source outside own scope")
    return _collect(frame, metadata, lock, deadline_ns, binary, expected_hash)


def collect_alias_and_source_map(frame, metadata, lock, deadline_ns):
    result = _collect(frame, metadata, lock, deadline_ns, GIT, GIT_SHA256, _alias=True)
    from .msrv_git_verify import revalidate_alias_and_source_map
    if result != revalidate_alias_and_source_map(frame, metadata, lock):
        raise ValueError("initial/revalidation complete alias domain differs")
    return result


def collect_alias_fixture(frame, metadata, lock, deadline_ns, *, fixture_scope, binary, expected_hash):
    scope = F.safe(fixture_scope, directory=True)
    if not F.safe(frame, directory=True).is_relative_to(scope) or any(
            not F.safe(Path(p["manifest_path"])).is_relative_to(scope) for p in metadata["packages"]):
        raise ValueError("fixture source outside own scope")
    return _collect(frame, metadata, lock, deadline_ns, binary, expected_hash, _alias=True)
