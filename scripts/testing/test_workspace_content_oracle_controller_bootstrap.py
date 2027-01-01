"""Explicit LOCAL real bootstrap/cancellation probes, not Cargo-domain tests."""

import os
import select
import signal
import subprocess
import sys
import time
import unittest

from runner_platform.reporter import run_main_suite

from workspace_content_oracle_producer.common import ROOT, decode
from workspace_content_oracle_producer.identity import process_identity
from test_workspace_content_oracle_producer_support import frame_fixture

ROOT_ACTOR = '''
import sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
from workspace_content_oracle_controller.direct import wait_owned_root
from workspace_content_oracle_producer.common import ROOT, canonical
code = "import signal; signal.pause()" if sys.argv[3] == "interrupt" else "raise SystemExit(17)"
result = wait_owned_root([sys.executable, "-B", "-c", code], ROOT, Path(sys.argv[2]))
print(canonical(dict(code=result[0], interrupted=result[1], recovery=result[2])).decode(), flush=True)
'''

LOSS_ACTOR = '''
import select, sys, time
from pathlib import Path
sys.path.insert(0, sys.argv[1])
from workspace_content_oracle_producer.channel import receive_context
from workspace_content_oracle_producer.ownership import OwnerSession, OwnerLostError
from workspace_content_oracle_producer.io import capture
from workspace_content_oracle_producer.common import ROOT, write_json
frame = Path(sys.argv[2])
context, identities = receive_context(ROOT, frame, int(sys.argv[3]))
owner = OwnerSession(frame, context, identities)
while time.monotonic() < context["deadline_monotonic"]:
    try:
        owner.check()
    except OwnerLostError as error:
        try:
            capture([sys.executable, "-B", "-c", "raise AssertionError('must not launch')"],
                    ROOT, frame, "after-owner-loss", context["deadline_monotonic"], owner)
        except OwnerLostError:
            write_json(frame / "owner-loss.refused.json", dict(refused=True, release_evidence=False))
            owner.recover(error)
        raise AssertionError("owner loss allowed a new payload")
    select.select([], [], [], min(0.02, max(0, context["deadline_monotonic"] - time.monotonic())))
raise AssertionError("owner loss was not observed")
'''

LOSS_CONTROLLER = '''
import os, sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
from test_workspace_content_oracle_controller_ipc_support import OwnedProbe
from test_workspace_content_oracle_controller_bootstrap import LOSS_ACTOR
probe = OwnedProbe(frame=Path(sys.argv[2]), actor=LOSS_ACTOR, timeout_seconds=3)
assert probe.issue() == 0
os._exit(0)
'''


class BootstrapProbes:
    def spawn(self, frame, code, *args):
        output = (frame / "bootstrap.stdout").open("xb")
        errors = (frame / "bootstrap.stderr").open("xb")
        process = subprocess.Popen([sys.executable, "-B", "-c", code,
                                    str(ROOT / "scripts/testing"), str(frame), *args],
                                   stdout=output, stderr=errors)
        self.addCleanup(output.close)
        self.addCleanup(errors.close)
        def close():
            if process.poll() is None:
                process.terminate()
            process.wait(timeout=3)
        self.addCleanup(close)
        return process

    def await_file(self, path, process, seconds=5):
        deadline = time.monotonic() + seconds
        while not path.exists() and time.monotonic() < deadline:
            if process.poll() is not None:
                break
            select.select([], [], [], min(0.02, max(0, deadline - time.monotonic())))
        self.assertTrue(path.exists(), str(path))

    def test_actual_root_exit_is_observed_and_preserved_without_cleanup_claim(self):
        frame, _ = frame_fixture(self)
        process = self.spawn(frame, ROOT_ACTOR, "exit")
        self.assertEqual(process.wait(timeout=5), 0)
        result = decode((frame / "bootstrap.stdout").read_bytes())
        self.assertEqual(result["code"], 17)
        self.assertFalse(result["recovery"]["cleanup_complete"])
        self.assertFalse((frame / "comparison.final.json").exists())

    def test_callable_interrupt_reaps_owned_root_and_retains_incomplete_frame(self):
        frame, _ = frame_fixture(self)
        process = self.spawn(frame, ROOT_ACTOR, "interrupt")
        self.await_file(frame / "controller-owned-root.json", process)
        process.send_signal(signal.SIGINT)
        self.assertEqual(process.wait(timeout=5), 0)
        result = decode((frame / "bootstrap.stdout").read_bytes())
        self.assertTrue(result["interrupted"])
        self.assertNotEqual(result["code"], 0)
        self.assertFalse(result["recovery"]["cleanup_complete"])
        self.assertTrue(frame.is_dir())

    def test_actual_owner_loss_refuses_new_payload_and_stops_only_registered_timer(self):
        frame, _ = frame_fixture(self)
        process = self.spawn(frame, LOSS_CONTROLLER)
        self.assertEqual(process.wait(timeout=5), 0, (frame / "bootstrap.stderr").read_text())
        deadline = time.monotonic() + 5
        marker = frame / "owner-loss.refused.json"
        while not marker.exists() and time.monotonic() < deadline:
            select.select([], [], [], min(0.02, max(0, deadline - time.monotonic())))
        self.assertTrue(marker.exists(), (frame / "probe-stage.stderr").read_text())
        self.assertFalse((frame / "after-owner-loss.invocation.json").exists())
        timer = decode((frame / "registered-stage.json").read_bytes())["stage"]
        while time.monotonic() < deadline:
            try:
                current = process_identity(timer["pid"], deadline)
            except subprocess.CalledProcessError:
                break
            if current["started"] != timer["started"]:
                break
            select.select([], [], [], min(0.02, max(0, deadline - time.monotonic())))
        else:
            self.fail("owned timer still observed after the bounded owner-loss probe")

    def test_short_lived_root_exit_23_is_not_interruption(self):
        from workspace_content_oracle_controller.direct import wait_owned_root
        for iteration in range(12):
            with self.subTest(iteration=iteration):
                frame, _ = frame_fixture(self)
                code, interrupted, recovery = wait_owned_root(
                    [sys.executable, "-B", "-c", "raise SystemExit(23)"], ROOT, frame)
                self.assertEqual(code, 23)
                self.assertFalse(interrupted)
                self.assertFalse(recovery["cleanup_complete"])
                self.assertFalse((frame / "supervisor-stage-authority.json").exists())


if __name__ == "__main__":
    from workspace_content_oracle_producer.platforms import require_controller_platform
    require_controller_platform()

    class LocalBootstrapProbes(BootstrapProbes, unittest.TestCase):
        """Explicit local process evidence, excluded from portable unit discovery."""

    run_main_suite()
