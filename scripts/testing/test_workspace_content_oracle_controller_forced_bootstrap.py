"""LOCAL real 11s TERM-ignore -> KILL -> 1s wait; never production gate evidence."""

import json
import os
import select
import signal
import subprocess
import sys
import time
import unittest

from runner_platform.reporter import run_main_suite

from workspace_content_oracle_producer.common import ROOT, decode, write_json
from workspace_content_oracle_producer.identity import process_identity
from test_workspace_content_oracle_producer_support import frame_fixture

STAGE = '''
import os, signal, sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
from workspace_content_oracle_producer.channel import receive_context
from workspace_content_oracle_producer.common import ROOT, write_json
from workspace_content_oracle_producer.ownership import OwnerSession
signal.signal(signal.SIGTERM, signal.SIG_DFL)
frame = Path(sys.argv[2])
context, identities = receive_context(ROOT, frame, int(sys.argv[3]))
OwnerSession(frame, context, identities).check()
write_json(frame / "forced-stage.ready.json", dict(deadline=context["deadline_monotonic"],
           pgid=os.getpgrp(), nice=os.getpriority(os.PRIO_PROCESS, 0)))
signal.pause()
'''

CONTROLLER = '''
import os, signal, sys, time
from pathlib import Path
sys.path.insert(0, sys.argv[1])
from workspace_content_oracle_producer.common import write_json
from test_workspace_content_oracle_controller_ipc_support import OwnedProbe
from test_workspace_content_oracle_controller_forced_bootstrap import STAGE
signal.signal(signal.SIGTERM, signal.SIG_IGN)
frame = Path(sys.argv[2])
deadline = float((frame / "deadline.stdout").read_text("ascii"))
write_json(frame / "forced-root.ready.json", dict(pid=os.getpid(),
           term_ignored=signal.getsignal(signal.SIGTERM) == signal.SIG_IGN,
           deadline=deadline, nice=os.getpriority(os.PRIO_PROCESS, 0)))
probe = OwnedProbe(frame=frame, actor=STAGE, original_deadline=deadline,
                   timeout_seconds=deadline - time.monotonic())
assert probe.issue() == 0
signal.pause()
'''

SUPERVISOR = '''
import subprocess, sys, time
from pathlib import Path
sys.path.insert(0, sys.argv[1])
from workspace_content_oracle_producer.common import ROOT, write_json
from workspace_content_oracle_controller.direct import wait_owned_root
from test_workspace_content_oracle_controller_forced_bootstrap import CONTROLLER
frame = Path(sys.argv[2])
command = [sys.executable, "-B", "-c", CONTROLLER, sys.argv[1], sys.argv[2]]
methods = {getattr(subprocess.Popen, name).__code__: name for name in ("wait", "terminate", "kill")}
events = []
def observe(stack, event, result):
    name = methods.get(stack.f_code)
    child = stack.f_locals.get("self")
    if name and event in ("call", "return") and child.args == command:
        events.append(dict(method=name, event=event, pid=child.pid, at=time.monotonic(),
                           timeout=stack.f_locals.get("timeout"), result=result))
sys.setprofile(observe)
try:
    result = wait_owned_root(command, ROOT, frame)
finally:
    sys.setprofile(None)
    write_json(frame / "forced-methods.json", dict(events=events, observation_only=True))
write_json(frame / "forced-result.json", dict(code=result[0], interrupted=result[1],
           recovery=result[2], finished=time.monotonic(), release_evidence=False))
'''


class ForcedBootstrapProbes:
    def await_status(self, frame, name, process, deadline):
        while time.monotonic() < deadline:
            path = frame / name
            if path.exists() and path.stat().st_size:
                try:
                    return decode(path.read_bytes())
                except json.JSONDecodeError:
                    pass
            if process.poll() is not None:
                break
            select.select([], [], [], min(0.02, max(0, deadline - time.monotonic())))
        self.fail(f"owned supervisor did not reach {name} before deadline")

    def test_real_forced_root_kill_reaps_and_recovers_only_registered_stage(self):
        self.assertEqual(os.getpriority(os.PRIO_PROCESS, 0), 19)
        frame, context = frame_fixture(self, deadline_seconds=25)
        deadline = context["deadline_monotonic"]
        output = (frame / "forced-supervisor.stdout").open("xb")
        errors = (frame / "forced-supervisor.stderr").open("xb")
        self.addCleanup(output.close)
        self.addCleanup(errors.close)
        process = subprocess.Popen([sys.executable, "-B", "-c", SUPERVISOR,
                                    str(ROOT / "scripts/testing"), str(frame)],
                                   cwd=ROOT, stdout=output, stderr=errors)
        def close():
            if process.poll() is None:
                process.terminate()
            try:
                process.wait(timeout=max(0.1, deadline + 4 - time.monotonic()))
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=1)
        self.addCleanup(close)
        ready = self.await_status(frame, "forced-root.ready.json", process, deadline)
        stage = self.await_status(frame, "forced-stage.ready.json", process, deadline)
        authority = self.await_status(frame, "supervisor-stage-authority.json", process, deadline)
        self.assertTrue(ready["term_ignored"])
        self.assertEqual(ready["pid"], authority["controller"]["pid"])
        self.assertEqual(stage["pgid"], authority["stage"]["pgid"])
        self.assertEqual((ready["nice"], stage["nice"]), (19, 19))
        self.assertEqual((ready["deadline"], stage["deadline"]), (deadline, deadline))
        self.assertEqual(float((frame / "deadline.stdout").read_text("ascii")), deadline)
        sent = time.monotonic()
        process.send_signal(signal.SIGINT)
        # 新規probeの25秒budgetは登録待ち、実11秒+1秒wait、timer grace1秒とgroup再観測を覆う。
        self.assertEqual(process.wait(timeout=max(0.1, deadline - time.monotonic())), 0)
        result = decode((frame / "forced-result.json").read_bytes())
        self.assertEqual(result["code"], -signal.SIGKILL)
        self.assertTrue(result["interrupted"])
        self.assertTrue(result["recovery"]["cleanup_complete"])
        self.assertEqual(result["recovery"]["scope"], "registered stage PGID only")
        observed = decode((frame / "controller-observed-exit.json").read_bytes())
        self.assertEqual(observed["observed_returncode"], -signal.SIGKILL)
        events = decode((frame / "forced-methods.json").read_bytes())["events"]
        waits = [e for e in events if e["method"] == "wait" and e["timeout"] == 11]
        self.assertEqual([e["event"] for e in waits], ["call", "return"])
        self.assertGreaterEqual(waits[1]["at"] - waits[0]["at"], 11)
        self.assertIsNone(waits[1]["result"])
        kill = next(e for e in events if e["method"] == "kill" and e["event"] == "call")
        reaped = next(e for e in events if e["method"] == "wait" and e["timeout"] == 1
                      and e["event"] == "return" and e["result"] == -signal.SIGKILL)
        self.assertLessEqual(sent, waits[0]["at"])
        self.assertLessEqual(waits[1]["at"], kill["at"])
        self.assertLessEqual(kill["at"], reaped["at"])
        with self.assertRaises(subprocess.CalledProcessError):
            process_identity(ready["pid"], deadline)
        scan = subprocess.run(["ps", "-axo", "pid=,pgid=,ucomm="], capture_output=True,
                              check=True, timeout=min(0.5, deadline - time.monotonic()),
                              env=dict(os.environ, LC_ALL="C"))
        rows = [row.decode("ascii") for row in scan.stdout.splitlines()
                if len(row.split(None, 2)) == 3 and int(row.split(None, 2)[1]) == stage["pgid"]]
        write_json(frame / "forced-group.json", dict(pgid=stage["pgid"], rows=rows,
                   ps_exit=scan.returncode, observed_at=time.monotonic(), release_evidence=False))
        self.assertEqual(rows, [])
        self.assertFalse((frame / "comparison.final.json").exists())


if __name__ == "__main__":
    from workspace_content_oracle_producer.platforms import require_controller_platform
    require_controller_platform()

    class LocalForcedBootstrap(ForcedBootstrapProbes, unittest.TestCase):
        """Explicit owned macOS/POSIX probe, absent from portable UNIT discovery."""

    run_main_suite()
