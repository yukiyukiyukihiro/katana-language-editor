"""Issue current-frame context only after observing the actual owned stage."""

import os
import select
import secrets
import stat

from workspace_content_oracle_producer.common import (
    ROOT, TOOLCHAIN, canonical, decode, file_sha, fixed_frame, remaining, sha, write_json,
)
from workspace_content_oracle_producer.identity import process_identity
from workspace_content_oracle_producer.snapshots import frozen_list_digest
from workspace_content_oracle_producer.platforms import fcntl, require_controller_platform
from workspace_content_oracle_producer.ownership import observe_timer


def send_envelope(frame, fd, context, identities):
    require_controller_platform()
    if not stat.S_ISFIFO(os.fstat(fd).st_mode):
        raise ValueError("controller must issue through its owned pipe")
    envelope = dict(context=context, identities=identities, sha256=sha(canonical(context)))
    message = canonical(envelope) + b"\n"
    token = sha(message).encode("ascii") + b"\n"
    if len(message) > 4096 or len(token) > os.fpathconf(fd, "PC_PIPE_BUF"):
        raise ValueError("context or admission token exceeds its size limit")
    with (frame / "controller-context.json").open("xb") as stream:
        stream.write(message)
    fcntl.fcntl(fd, fcntl.F_SETFL, fcntl.fcntl(fd, fcntl.F_GETFL) | os.O_NONBLOCK)
    _, writable, _ = select.select([], [fd], [], remaining(context["deadline_monotonic"]))
    if not writable or os.write(fd, token) != len(token):
        raise ValueError("controller admission delivery failed")


def issue(frame, controller_pid, stage_pgid, deadline, channel_fd):
    require_controller_platform()
    _, frame = fixed_frame(ROOT, frame)
    if deadline != float((frame / "deadline.stdout").read_text("ascii").strip()):
        raise ValueError("issuance deadline differs from original controller deadline")
    if remaining(deadline) > 600:
        raise ValueError("issuance deadline exceeds 600 seconds")
    controller = process_identity(controller_pid, deadline)
    stage = process_identity(stage_pgid, deadline)
    write_json(frame / "owner-observations.json", dict(controller=controller, stage=stage))
    if (os.getppid() != controller_pid
            and process_identity(os.getppid(), deadline)["ppid"] != controller_pid):
        raise ValueError("issuer is not a direct controller/timeout child")
    if (stage["pgid"] != stage_pgid or stage["ppid"] != controller_pid
            or controller["pgid"] == stage_pgid):
        raise ValueError("cannot establish distinct controller-owned stage group")
    registered = decode((frame / "registered-stage.json").read_bytes())
    if registered["controller"] != controller or registered["stage"] != stage:
        raise ValueError("supervisor registration differs from actual stage owner")
    ready = decode((frame / "controller-channel.ready.json").read_bytes())
    if type(ready) is not dict or set(ready) != {"pid", "pgid"}:
        raise ValueError("invalid stage readiness record")
    actor = process_identity(ready["pid"], deadline)
    if actor["pgid"] != stage_pgid or ready["pgid"] != stage_pgid:
        raise ValueError("stage readiness belongs to another group")
    context = dict(root=str(ROOT), frame=str(frame), controller_pid=controller_pid,
                   stage_pgid=stage_pgid, run_nonce=secrets.token_hex(32),
                   deadline_monotonic=deadline, toolchain=TOOLCHAIN,
                   source_snapshot_sha256=file_sha(frame / "git-state-before.nul"),
                   source_freeze_sha256=frozen_list_digest(frame),
                   root_lock_sha256=file_sha(ROOT / "Cargo.lock"),
                   oracle_lock_sha256=file_sha(ROOT / "tools/katana-authoring-oracle/Cargo.lock"))
    for name in ("prepare.complete", "started-at.txt", "git-state-before.nul", "source.sha256"):
        if (frame / name).is_symlink() or not (frame / name).is_file():
            raise ValueError("controller prepare/start evidence missing")
    if file_sha(frame / "Cargo.lock.before") != context["root_lock_sha256"]:
        raise ValueError("root lock changed after prepare")
    timer = observe_timer(stage_pgid, deadline)
    if registered["timer"] != timer:
        raise ValueError("registered timer identity changed before admission")
    send_envelope(frame, channel_fd, context, dict(controller=controller, stage=stage, timer=timer))
