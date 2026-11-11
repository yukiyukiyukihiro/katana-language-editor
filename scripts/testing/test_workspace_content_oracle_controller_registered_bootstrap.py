"""LOCAL known-stage interruption recovery, using actual owned Python actors."""

import signal
import subprocess
import sys
import unittest

from runner_platform.reporter import run_main_suite

from workspace_content_oracle_producer.common import ROOT, decode
from test_workspace_content_oracle_producer_support import frame_fixture
from test_workspace_content_oracle_controller_bootstrap import BootstrapProbes

STAGE = '''
import signal, sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
from workspace_content_oracle_producer.channel import receive_context
from workspace_content_oracle_producer.common import ROOT, write_json
from workspace_content_oracle_producer.ownership import OwnerSession
frame = Path(sys.argv[2])
context, identities = receive_context(ROOT, frame, int(sys.argv[3]))
OwnerSession(frame, context, identities).check()
write_json(frame / "bootstrap-stage.active.json", dict(python_only=True))
signal.pause()
'''

CONTROLLER = '''
import signal, sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
from test_workspace_content_oracle_controller_registered_bootstrap import STAGE
from test_workspace_content_oracle_controller_ipc_support import OwnedProbe
probe = OwnedProbe(frame=Path(sys.argv[2]), actor=STAGE, timeout_seconds=3)
assert probe.issue() == 0
signal.pause()
'''

SUPERVISOR = '''
import sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
from workspace_content_oracle_producer.common import ROOT, canonical
from workspace_content_oracle_controller.direct import wait_owned_root
from test_workspace_content_oracle_controller_registered_bootstrap import CONTROLLER
result = wait_owned_root([sys.executable, "-B", "-c", CONTROLLER, sys.argv[1], sys.argv[2]],
                         ROOT, Path(sys.argv[2]))
print(canonical(dict(code=result[0], interrupted=result[1], recovery=result[2])).decode(), flush=True)
'''


class RegisteredProbes:
    spawn = BootstrapProbes.spawn
    await_file = BootstrapProbes.await_file

    def test_real_registered_stage_is_recovered_after_root_interrupt(self):
        frame, _ = frame_fixture(self)
        process = self.spawn(frame, SUPERVISOR)
        self.await_file(frame / "bootstrap-stage.active.json", process)
        self.await_file(frame / "supervisor-stage-authority.json", process)
        process.send_signal(signal.SIGINT)
        self.assertEqual(process.wait(timeout=6), 0, (frame / "bootstrap.stderr").read_text())
        result = decode((frame / "bootstrap.stdout").read_bytes())
        self.assertNotEqual(result["code"], 0)
        self.assertTrue(result["interrupted"])
        self.assertTrue(result["recovery"]["cleanup_complete"])
        self.assertEqual(result["recovery"]["scope"], "registered stage PGID only")
        self.assertFalse((frame / "comparison.final.json").exists())

    def test_rendered_shell_syntax_without_running_the_guard(self):
        frame, _ = frame_fixture(self)
        for source in frame.glob("*.sh"):
            result = subprocess.run(["bash", "-n", str(source)], capture_output=True,
                                    check=False, timeout=2)
            self.assertEqual(result.returncode, 0, result.stderr)

    def test_forged_record_cannot_register_another_owned_roots_stage(self):
        import os
        import time
        from test_workspace_content_oracle_controller_ipc_support import OwnedProbe
        from workspace_content_oracle_controller.registry import publish_observed_stage, register_stage
        from workspace_content_oracle_controller.direct import recover_registered
        from workspace_content_oracle_producer.common import write_json
        from workspace_content_oracle_producer.identity import process_identity
        frame, _ = frame_fixture(self)
        root = subprocess.Popen([sys.executable, "-B", "-c", "import signal; signal.pause()"])
        def close_root():
            if root.poll() is None:
                root.terminate()
            root.wait(timeout=2)
        self.addCleanup(close_root)
        probe = OwnedProbe(frame=frame)
        self.addCleanup(probe.close)
        self.await_file(frame / "controller-channel.ready.json", probe.child)
        record = publish_observed_stage(frame, os.getpid())
        observed_root = process_identity(root.pid, time.monotonic() + 2)
        record["controller"] = observed_root
        (frame / "registered-stage.json").unlink()
        write_json(frame / "registered-stage.json", record)
        with self.assertRaisesRegex(ValueError, "distinct ready child"):
            register_stage(frame, root, observed_root)
        self.assertFalse(recover_registered(frame, record, time.monotonic() + 1)["cleanup_complete"])
        self.assertIsNone(probe.child.poll())
        self.assertIsNone(root.poll())


if __name__ == "__main__":
    from workspace_content_oracle_producer.platforms import require_controller_platform
    require_controller_platform()

    class LocalRegisteredProbes(RegisteredProbes, unittest.TestCase):
        """Explicit known-PGID evidence, not generic descendant recovery support."""

    run_main_suite()
