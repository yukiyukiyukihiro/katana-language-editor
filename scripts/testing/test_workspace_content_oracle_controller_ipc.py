"""Real channel/PGID/nice probes using only children owned by this test process."""

import os
import select
import time
import unittest

from runner_platform.reporter import run_main_suite

from workspace_content_oracle_producer.common import decode
from test_workspace_content_oracle_controller_ipc_support import OwnedProbe, environment


class ControllerIPC:
    def probe(self, **kwargs):
        probe = OwnedProbe(case=self, **kwargs)
        self.addCleanup(probe.close)
        return probe

    def test_real_issuer_channel_lineage_and_actual_nice(self):
        probe = self.probe()
        self.assertEqual(probe.issue(), 0)
        self.assertEqual(probe.finish(), 0, probe.error())
        result = decode(probe.output())
        self.assertTrue(result["transport_only"])
        self.assertTrue(result["channel_closed"])
        self.assertEqual(result["nice"], 19)
        self.assertEqual(result["pgid"], probe.child.pid)
        self.assertNotEqual(result["pgid"], os.getpgrp())
        self.assertEqual(result["nonce"], probe.context()["run_nonce"])
        self.assertFalse((probe.frame / "comparison.final.json").exists())

    def test_actual_gnu_timeout_stage_group_shape(self):
        probe = self.probe(timeout_owner=True)
        self.assertEqual(probe.issue(), 0, (probe.frame / "owner-observations.json").read_text())
        self.assertEqual(probe.finish(), 0, probe.error())
        self.assertEqual(decode(probe.output())["pgid"], probe.child.pid)

    def test_channel_wait_is_bounded_without_blocking_own_observer(self):
        probe = self.probe(deadline_seconds=0.3)
        observations = 0
        deadline = time.monotonic() + 3
        while probe.child.poll() is None and time.monotonic() < deadline:
            os.fstat(probe.write_fd)
            observations += 1
            select.select([], [], [], min(0.02, max(0, deadline - time.monotonic())))
        self.assertNotEqual(probe.finish(), 0)
        self.assertGreater(observations, 0)
        self.assertIn("deadline", probe.error())

    def test_real_channel_eof_and_oversized_message_fail(self):
        for message in (b"", b"x" * 4097):
            with self.subTest(size=len(message)):
                probe = self.probe()
                if message:
                    os.write(probe.write_fd, message)
                probe.close_writer()
                self.assertNotEqual(probe.finish(), 0)
                self.assertFalse((probe.frame / "controller-context.consumed").exists())

    def test_existing_context_cannot_be_reissued(self):
        probe = self.probe()
        self.assertEqual(probe.issue(), 0)
        self.assertEqual(probe.finish(), 0, probe.error())
        self.assertNotEqual(probe.issue(), 0)

    def test_real_producer_rejects_wrong_environment_before_any_command(self):
        probe = self.probe(producer=True, env=dict(environment(), CARGO_BUILD_JOBS="2"))
        self.assertEqual(probe.issue(), 0)
        self.assertEqual(probe.finish(), 2, probe.error())
        self.assertIn("actual build environment", probe.error())
        self.assertEqual(list(probe.frame.glob("*.invocation.json")), [])
        self.assertFalse((probe.frame / "comparison.provisional.json").exists())

    def test_issuer_rejects_changed_prepared_lock_without_releasing_stage(self):
        probe = self.probe()
        (probe.frame / "Cargo.lock.before").write_bytes(b"unit changed saved lock")
        self.assertNotEqual(probe.issue(), 0)
        self.assertFalse((probe.frame / "controller-context.json").exists())
        probe.close_writer()
        self.assertNotEqual(probe.finish(), 0)

    def test_real_issuer_rejects_reader_in_another_owned_group(self):
        owner = self.probe()
        reader = self.probe()
        self.assertNotEqual(reader.issue(stage_pgid=owner.child.pid), 0)
        self.assertFalse((reader.frame / "controller-context.json").exists())
        reader.close_writer()
        self.assertNotEqual(reader.finish(), 0)
        self.assertEqual(list(reader.frame.glob("*.invocation.json")), [])

    def test_issuer_refuses_a_stale_original_deadline(self):
        probe = self.probe()
        probe.deadline += 1
        self.assertNotEqual(probe.issue(), 0)
        self.assertFalse((probe.frame / "controller-context.json").exists())
        probe.close_writer()
        self.assertNotEqual(probe.finish(), 0)


if __name__ == "__main__":
    from workspace_content_oracle_producer.platforms import require_controller_platform

    require_controller_platform()

    class LocalControllerIPC(ControllerIPC, unittest.TestCase):
        """Explicit local positive suite, not a portable discovery pass."""

    run_main_suite()
