"""One-shot inherited read channel; environment strings are not admission."""

import os
import re
import select
import stat

from .common import CONTEXT_KEYS, TOOLCHAIN, canonical, decode, remaining, sha, write_json
from .platforms import fcntl, require_controller_platform

MAX_MESSAGE = 65


def validate_context(context, root, frame, deadline):
    if type(context) is not dict or set(context) != CONTEXT_KEYS:
        raise ValueError("invalid controller context fields")
    if (context["root"] != str(root) or context["frame"] != str(frame)
            or context["toolchain"] != TOOLCHAIN
            or context["deadline_monotonic"] != deadline):
        raise ValueError("controller context does not match this frame")
    for name in ("controller_pid", "stage_pgid"):
        if type(context[name]) is not int or context[name] <= 1:
            raise ValueError("invalid owner identifier")
    if not isinstance(context["run_nonce"], str) or not re.fullmatch(
            r"[0-9a-f]{64}", context["run_nonce"]):
        raise ValueError("invalid run nonce")
    for name, value in context.items():
        if name.endswith("sha256") and (type(value) is not str or not re.fullmatch(
                r"[0-9a-f]{64}", value)):
            raise ValueError("invalid controller digest")
    if remaining(deadline) > 600:
        raise ValueError("controller deadline exceeds 600 seconds")


def receive_context(root, frame, fd):
    require_controller_platform()
    try:
        if type(fd) is not int or fd < 3:
            raise ValueError("inherited controller channel is required")
        if (not stat.S_ISFIFO(os.fstat(fd).st_mode)
                or fcntl.fcntl(fd, fcntl.F_GETFL) & os.O_ACCMODE != os.O_RDONLY):
            raise ValueError("controller channel must be a read-only pipe")
        os.set_inheritable(fd, False)
        deadline = float((frame / "deadline.stdout").read_text("ascii").strip())
        remaining(deadline)
        write_json(frame / "controller-channel.ready.json", dict(pid=os.getpid(), pgid=os.getpgrp()))
        data = bytearray()
        while not data.endswith(b"\n"):
            readable, _, _ = select.select([fd], [], [], remaining(deadline))
            if not readable:
                raise TimeoutError("controller channel deadline expired")
            chunk = os.read(fd, MAX_MESSAGE + 1 - len(data))
            if not chunk:
                raise ValueError("controller channel closed before admission")
            data.extend(chunk)
            if len(data) > MAX_MESSAGE or b"\n" in data[:-1]:
                raise ValueError("invalid controller channel framing")
        with (frame / "controller-context.json").open("rb") as stream:
            record = stream.read(4097)
        if len(record) > 4096 or bytes(data) != sha(record).encode("ascii") + b"\n":
            raise ValueError("channel and controller record differ")
        envelope = decode(record)
        if type(envelope) is not dict or set(envelope) != {"context", "identities", "sha256"}:
            raise ValueError("invalid controller envelope")
        context = envelope["context"]
        validate_context(context, root, frame, deadline)
        if envelope["sha256"] != sha(canonical(context)):
            raise ValueError("controller context digest differs")
        with (frame / "controller-context.consumed").open("xb") as stream:
            stream.write(context["run_nonce"].encode("ascii"))
        return context, envelope["identities"]
    finally:
        if type(fd) is int and fd >= 3:
            os.close(fd)
