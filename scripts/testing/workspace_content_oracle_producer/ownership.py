"""Check a recorded controller and GNU timeout, never a generic process tree."""

import os
import re
import select
import signal
import subprocess
import time
from pathlib import Path

from .common import remaining, write_json
from .identity import process_identity, verify_lineage


class OwnerLostError(RuntimeError):
    """No new payload process may start without live recorded ownership."""


def observe_timer(pid, deadline):
    identity = process_identity(pid, deadline)
    result = subprocess.run(["ps", "-o", "ucomm=,args=", "-p", str(pid)],
                            capture_output=True, check=True,
                            timeout=min(0.5, remaining(deadline)), env=dict(os.environ, LC_ALL="C"))
    comm, args = result.stdout.decode("utf-8", "strict").strip().split(None, 1)
    return dict(identity=identity, comm=comm, args=args)


def validate_timer(timer):
    if type(timer) is not dict or set(timer) != {"identity", "comm", "args"}:
        raise OwnerLostError("registered GNU timeout identity is missing")
    parts = timer["args"].split(None, 3)
    if (Path(timer["comm"]).name not in {"gtimeout", "timeout"} or len(parts) != 4
            or Path(parts[0]).name not in {"gtimeout", "timeout"}):
        raise OwnerLostError("stage owner is not the registered GNU timeout")
    grace = re.fullmatch(r"--kill-after=([0-9]+(?:\.[0-9]+)?)s", parts[1])
    duration = re.fullmatch(r"([0-9]+(?:\.[0-9]+)?)s", parts[2])
    if (not grace or not duration or not 0 < float(grace[1]) <= 10
            or not 0 < float(duration[1]) <= 600):
        raise OwnerLostError("registered timer exceeds the existing deadline/grace")


class OwnerSession:
    def __init__(self, frame, context, identities):
        self.frame, self.context, self.identities = frame, context, identities
        self.deadline = context["deadline_monotonic"]

    def check(self):
        try:
            validate_timer(self.identities.get("timer"))
            verify_lineage(self.context, self.identities)
            if observe_timer(self.context["stage_pgid"], self.deadline) != self.identities["timer"]:
                raise OwnerLostError("registered timer identity or command changed")
        except Exception as error:
            raise OwnerLostError(f"live controller/timer ownership lost: {error}") from error

    def verified_timer(self, observation_deadline):
        original = self.identities.get("timer")
        validate_timer(original)
        current = observe_timer(self.context["stage_pgid"], observation_deadline)
        keys = ("pid", "pgid", "started")
        if (any(current["identity"][key] != original["identity"][key] for key in keys)
                or current["comm"] != original["comm"] or current["args"] != original["args"]
                or current["identity"]["pgid"] != os.getpgrp()):
            raise OwnerLostError("cannot verify the still-owned GNU timeout; no signal sent")
        return current["identity"]["pid"]

    def recover(self, error):
        limit = self.deadline + 11
        signal.signal(signal.SIGTERM, signal.SIG_DFL)
        signal.signal(signal.SIGINT, signal.SIG_IGN)
        try:
            write_json(self.frame / "producer-stop-request.json", dict(
                error=repr(error), cleanup_complete=False, release_evidence=False))
        except OSError:
            # 通知不能でも無期限待機せず、確認済みtimer以外には触れない。
            pass
        notified_timer = False
        while time.monotonic() < limit:
            try:
                controller = process_identity(self.context["controller_pid"], limit)
                alive = controller == self.identities["controller"]
            except Exception:
                alive = False
            if not alive and not notified_timer:
                timer_pid = self.verified_timer(limit)
                os.kill(timer_pid, signal.SIGTERM)
                notified_timer = True
            select.select([], [], [], min(0.1, max(0, limit - time.monotonic())))
        raise OwnerLostError(f"owned recovery deadline exceeded; cleanup unconfirmed: {error!r}")
