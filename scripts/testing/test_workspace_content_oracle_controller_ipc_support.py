"""Real owned Python processes for transport probes, never Rust substitutes."""

import os
import select
import subprocess
import sys
import time

from workspace_content_oracle_producer.common import ROOT, decode
from workspace_content_oracle_controller.registry import publish_observed_stage
from test_workspace_content_oracle_producer_support import frame_fixture

PROBE = '''
import errno, os, sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
from workspace_content_oracle_producer.channel import receive_context
from workspace_content_oracle_producer.identity import verify_lineage
from workspace_content_oracle_producer.build import require_environment
from workspace_content_oracle_producer.common import ROOT, canonical
context, identities = receive_context(ROOT, Path(sys.argv[2]), int(sys.argv[3]))
verify_lineage(context, identities)
require_environment(ROOT)
try:
    os.fstat(int(sys.argv[3]))
except OSError as error:
    if error.errno != errno.EBADF:
        raise
else:
    raise AssertionError("admission descriptor remained open")
print(canonical(dict(transport_only=True, nice=os.getpriority(os.PRIO_PROCESS, 0),
                     channel_closed=True, pgid=os.getpgrp(), nonce=context["run_nonce"])).decode(), flush=True)
'''


def environment():
    return dict(os.environ, CARGO_BUILD_JOBS="1", CARGO_NET_OFFLINE="true",
                CARGO_TARGET_DIR=str(ROOT / "target"), RUSTUP_TOOLCHAIN="1.99.1",
                RUSTUP_AUTO_INSTALL="0")


class OwnedProbe:
    def __init__(self, frame=None, deadline_seconds=8, producer=False, env=None,
                 timeout_owner=True, timeout_seconds=4, actor=None, actor_args=(), case=None,
                 original_deadline=None):
        priority = os.getpriority(os.PRIO_PROCESS, 0)
        if priority > 19:
            raise ValueError("LOCAL probe parent nice exceeds 19; cannot silently raise priority")
        self.frame, _ = frame_fixture(case) if frame is None else (frame, None)
        if original_deadline is None:
            self.deadline = time.monotonic() + deadline_seconds
            (self.frame / "deadline.stdout").write_text(str(self.deadline) + "\n")
        else:
            if (original_deadline != float((self.frame / "deadline.stdout").read_text("ascii"))
                    or not 0 < original_deadline - time.monotonic() <= 30):
                raise ValueError("LOCAL probe original deadline differs from prepared fixture")
            self.deadline = original_deadline
        self.read_fd, self.write_fd = os.pipe()
        self.stdout = (self.frame / "probe-stage.stdout").open("xb")
        self.stderr = (self.frame / "probe-stage.stderr").open("xb")
        if producer:
            command = [sys.executable, "-B", str(ROOT / "scripts/testing/workspace_content_oracle_producer.py"),
                       "--frame", str(self.frame), "--controller-fd", str(self.read_fd)]
        else:
            command = [sys.executable, "-B", "-c", PROBE if actor is None else actor,
                       str(ROOT / "scripts/testing"), str(self.frame), str(self.read_fd), *actor_args]
        if priority < 19:
            command = ["nice", "-n", str(19 - priority), *command]
        if timeout_owner:
            command = ["gtimeout", "--kill-after=1s", str(timeout_seconds) + "s", *command]
        self.timeout_owner = timeout_owner
        self.child = subprocess.Popen(command,
                                      pass_fds=(self.read_fd,), start_new_session=not timeout_owner,
                                      stdout=self.stdout, stderr=self.stderr,
                                      env=environment() if env is None else env)
        os.close(self.read_fd)

    def issue(self, stage_pgid=None):
        deadline = time.monotonic() + 2
        while (not (self.frame / "controller-channel.ready.json").exists()
               and self.child.poll() is None and time.monotonic() < deadline):
            select.select([], [], [], min(0.02, max(0, deadline - time.monotonic())))
        if not (self.frame / "registered-stage.json").exists():
            publish_observed_stage(self.frame, os.getpid())
        with (self.frame / "probe-issuer.stdout").open("ab") as output:
            with (self.frame / "probe-issuer.stderr").open("ab") as errors:
                result = subprocess.run([
                    sys.executable, "-B", str(ROOT / "scripts/testing/workspace_content_oracle_controller.py"),
                    "issue", "--frame", str(self.frame), "--controller-pid", str(os.getpid()),
                    "--stage-pgid", str(self.child.pid if stage_pgid is None else stage_pgid),
                    "--deadline", str(self.deadline),
                    "--channel-fd", str(self.write_fd)], pass_fds=(self.write_fd,),
                    stdout=output, stderr=errors, timeout=3, check=False)
        return result.returncode

    def finish(self):
        return self.child.wait(timeout=4)

    def close_writer(self):
        if self.write_fd is not None:
            os.close(self.write_fd)
            self.write_fd = None

    def close(self):
        self.close_writer()
        if self.child.poll() is None:
            self.child.terminate()
        try:
            self.child.wait(timeout=2)
        except subprocess.TimeoutExpired:
            self.child.kill()
            self.child.wait(timeout=2)
        self.stdout.close()
        self.stderr.close()

    def output(self):
        return (self.frame / "probe-stage.stdout").read_bytes()

    def error(self):
        return (self.frame / "probe-stage.stderr").read_text()

    def context(self):
        return decode((self.frame / "controller-context.json").read_bytes())["context"]
