"""Actual file-backed Python command I/O, not mocked Cargo or Rust validation."""

import subprocess
import sys
import unittest

from runner_platform.reporter import run_main_suite

from workspace_content_oracle_producer.common import ROOT, decode
from test_workspace_content_oracle_producer_support import frame_fixture
from test_workspace_content_oracle_controller_ipc_support import OwnedProbe

ACTOR = '''
import os, sys, time
from pathlib import Path
sys.path.insert(0, sys.argv[1])
from workspace_content_oracle_producer.io import capture
from workspace_content_oracle_producer.common import ROOT, canonical
from workspace_content_oracle_producer.channel import receive_context
from workspace_content_oracle_producer.ownership import OwnerSession
context, identities = receive_context(ROOT, Path(sys.argv[2]), int(sys.argv[3]))
owner = OwnerSession(Path(sys.argv[2]), context, identities)
script = "import os,sys; print(os.getpgrp()); print('diagnostic',file=sys.stderr); raise SystemExit(int(sys.argv[1]))"
raw, code = capture([sys.executable, "-B", "-c", script, sys.argv[4]], ROOT,
                    Path(sys.argv[2]), "io-probe", context["deadline_monotonic"], owner)
print(canonical(dict(observed_exit=code, child_pgid=int(raw), stage_pgid=os.getpgrp())).decode())
'''

TIMEOUT_ACTOR = '''
import sys, time
from pathlib import Path
sys.path.insert(0, sys.argv[1])
from workspace_content_oracle_producer.io import capture
from workspace_content_oracle_producer.common import ROOT
from workspace_content_oracle_producer.channel import receive_context
from workspace_content_oracle_producer.ownership import OwnerSession
context, identities = receive_context(ROOT, Path(sys.argv[2]), int(sys.argv[3]))
owner = OwnerSession(Path(sys.argv[2]), context, identities)
capture([sys.executable, "-B", "-c", "import signal; signal.pause()"], ROOT,
        Path(sys.argv[2]), "io-timeout", time.monotonic() + 0.1, owner)
raise AssertionError("timeout became success")
'''


class ProducerIO:
    def test_real_stdout_stderr_exit_and_inherited_group(self):
        for exit_code in (0, 17):
            with self.subTest(exit_code=exit_code):
                probe = OwnedProbe(case=self, actor=ACTOR, actor_args=(str(exit_code),))
                try:
                    self.assertEqual(probe.issue(), 0)
                    self.assertEqual(probe.finish(), 0, probe.error())
                    result = decode(probe.output())
                    self.assertEqual(result["observed_exit"], exit_code)
                    self.assertEqual(result["child_pgid"], probe.child.pid)
                    self.assertEqual(result["stage_pgid"], probe.child.pid)
                    self.assertEqual((probe.frame / "io-probe.stderr").read_bytes(), b"diagnostic\n")
                    self.assertEqual(decode((probe.frame / "io-probe.exit.json").read_bytes()),
                                     dict(exit_code=exit_code))
                finally:
                    probe.close()

    def test_actual_timeout_requests_outer_owner_and_never_returns_success(self):
        probe = OwnedProbe(case=self, actor=TIMEOUT_ACTOR, timeout_seconds=1.5)
        try:
            self.assertEqual(probe.issue(), 0)
            self.assertEqual(probe.finish(), 124, probe.error())
            request = decode((probe.frame / "producer-stop-request.json").read_bytes())
            self.assertIs(request["release_evidence"], False)
            self.assertIn("TimeoutExpired", request["error"])
            self.assertFalse((probe.frame / "io-timeout.exit.json").exists())
            self.assertFalse((probe.frame / "comparison.final.json").exists())
        finally:
            probe.close()


if __name__ == "__main__":
    from workspace_content_oracle_producer.platforms import require_controller_platform

    require_controller_platform()

    class LocalProducerIO(ProducerIO, unittest.TestCase):
        """Explicit local positive suite, not a portable discovery pass."""

    run_main_suite()
