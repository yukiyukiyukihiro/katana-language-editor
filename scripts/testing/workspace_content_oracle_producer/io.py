"""File-backed command capture inside the existing outer stage group."""

import os
import subprocess

from workspace_content_oracle_launch import defer_cancellation

from .common import remaining, write_json
from .platforms import require_controller_platform


def capture(command, root, frame, name, deadline, owner, env=None):
    require_controller_platform()
    owner.check()
    remaining(deadline)
    stdout, stderr = frame / (name + ".stdout"), frame / (name + ".stderr")
    write_json(frame / (name + ".invocation.json"), dict(
        argv=list(command), cwd=str(root), pgid=os.getpgrp(),
        nice=os.getpriority(os.PRIO_PROCESS, 0)))
    process = None
    with stdout.open("xb") as output, stderr.open("xb") as diagnostics:
        try:
            with defer_cancellation() as checkpoint:
                process = subprocess.Popen(command, cwd=root, stdin=subprocess.DEVNULL,
                                           stdout=output, stderr=diagnostics, env=env,
                                           close_fds=True, start_new_session=False)
                checkpoint()
                code = process.wait(timeout=remaining(deadline))
                checkpoint()
        except BaseException as error:
            if process is not None and process.poll() is None:
                owner.recover(error)
            raise
    write_json(frame / (name + ".exit.json"), dict(exit_code=code))
    remaining(deadline)
    return stdout.read_bytes(), code
