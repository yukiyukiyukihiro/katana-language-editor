"""Finite synthetic evidence tests, not build or live guard success."""

import json
import os
import time
import unittest

from . import msrv_files as F, msrv_adapter as M
from . import msrv_capture as Producer

from .prefixedsupport.normal_entry_fixtures import module_fixture
from .prefixedsupport.acceptance_files import scratch, create_file


def setUpModule():
    global RUN
    RUN = module_fixture(__file__).run


class Case(unittest.TestCase):
    def setUp(self):
        self.path = scratch(self, RUN)

    file = create_file


class ClockTests(Case):
    def test_seconds_to_ns_floor(self):
        self.assertEqual(M.seconds_ns("123.1234567899"), 123123456789)

    def test_unknown_units_and_noncanonical_seconds(self):
        for value in ("1e9", "NaN", "-1", "01.0", "+1", " 1", "1\n", 1.0):
            with self.subTest(value=value):
                with self.assertRaises(ValueError):
                    M.seconds_ns(value)

    def test_sample_beginning_not_end_controls_freshness(self):
        with self.assertRaises(ValueError):
            M.clocks(1, 3 * M.NS, 3 * M.NS)

    def test_both_wall_ends_and_duration(self):
        for case, values in (("reversed", (3, 2, 4)), ("now_before_finish", (1, 2, 0)),
                             ("stale", (0, 1, 3 * M.NS)), ("duration", (1, 3 * M.NS, 3 * M.NS)),
                             ("bool", (1, True, 2))):
            with self.subTest(case=case):
                with self.assertRaises(ValueError):
                    M.clocks(*values)
        M.clocks(1, M.NS, 2 * M.NS)

    def test_actual_ps_nonrecursive_raw(self):
        descriptor, rows = M.capture_ps(self.path / "ps", time.monotonic_ns() + 2 * M.NS)
        receipt = F.load(descriptor["path"])
        self.assertEqual(receipt["argv"], M.PROCESS_ARGV)
        self.assertEqual(receipt["exit_code"], 0)
        self.assertIn(os.getpid(), rows)
        M.clocks(receipt["started_ns"], receipt["finished_ns"], time.time_ns())
        self.assertTrue(F.receipt(receipt["stdout"]))

    def test_expired_ps_never_spawns(self):
        with self.assertRaises(ValueError):
            M.capture_ps(self.path / "ps", 0)
        self.assertFalse((self.path / "ps").exists())

    def test_atomic_ready_index_and_immutable_receipts(self):
        descriptor = F.dump(self.path / "receipt.json", {"complete": True})
        M.atomic_index(self.path, "ready.json", descriptor)
        M.atomic_index(self.path, "index.json", descriptor)
        self.assertEqual(F.receipt(F.load(self.path / "ready.json")), F.read(self.path / "receipt.json"))
        with self.assertRaises(FileExistsError):
            F.dump(self.path / "receipt.json", {"complete": False})
        self.assertFalse(any(p.name.startswith(".") for p in self.path.iterdir()))

    def test_policy_names_equal_fixed_producer(self):
        adapter = object.__new__(M.FixedAdapter)
        self.assertEqual(adapter.policy(), Producer.GUARD_POLICY)
        self.assertNotIn("du_df_interval_seconds", adapter.policy())
        self.assertNotIn("foreign_interval_seconds", adapter.policy())

    def test_nonce_reuse_rejected_before_any_spawn(self):
        adapter = M.FixedAdapter(self.path, {"run_id": "run"})
        adapter.nonce_used = True
        with self.assertRaisesRegex(ValueError, "already consumed"):
            adapter.child_nonce(self.path, {"run_id": "run"})

    def test_other_frame_and_run_rejected_before_spawn(self):
        adapter = M.FixedAdapter(self.path, {"run_id": "run"})
        with self.assertRaises(ValueError):
            adapter.freeze(self.path, {"run_id": "other"})

    def test_partial_process_snapshot_rejected(self):
        for raw in (b"", b"1 2 3 4\n", b"synthetic row\n"):
            with self.subTest(raw=raw):
                with self.assertRaises(ValueError):
                    M.process_rows(raw)

    def test_unknown_group_and_leader_pid_reuse_rejected(self):
        for group in (0, 1, None, True, "2"):
            with self.subTest(group=group):
                with self.assertRaises(ValueError):
                    M.live_topology({}, {"watcher_pid": 2, "timeout_pid": 3, "owned_pgid": group})
        rows = {2: {"name": "bash", "pgid": 5}, 3: {"name": "gtimeout", "pgid": 3, "ppid": 99}}
        with self.assertRaises(ValueError):
            M.live_topology(rows, {"watcher_pid": 2, "timeout_pid": 3, "owned_pgid": 3})

    def topology_fixture(self):
        def row(pid, parent, group, name):
            return {"pid": pid, "ppid": parent, "pgid": group, "uid": os.getuid(),
                    "name": name, "start": "start-" + str(pid), "state": "S"}
        rows = {10: row(10, 1, 9, "bash"), 20: row(20, 10, 20, "gtimeout"),
                30: row(30, 20, 20, "bash"), 40: row(40, 30, 20, "python3")}
        claim = {"watcher_pid": 10, "timeout_pid": 20, "owned_pgid": 20,
                 "process_identities": {str(pid): {k: rows[pid][k] for k in
                    ("start", "uid", "ppid", "pgid", "name")} for pid in (10, 20)}}
        return rows, claim

    def test_pure_topology_distinguishes_original_watcher_group(self):
        rows, claim = self.topology_fixture()
        self.assertEqual(M.topology(rows, claim, 40), {10, 20, 30, 40})
        rows[40]["pgid"] = 999
        with self.assertRaisesRegex(ValueError, "escapes"):
            M.topology(rows, claim, 40)

    def test_pure_topology_pid_reuse_and_dead_leader(self):
        rows, claim = self.topology_fixture()
        rows[20]["start"] = "new-start-for-same-pid"
        with self.assertRaisesRegex(ValueError, "PID reused"):
            M.topology(rows, claim, 40)
        rows[20]["start"] = "start-20"
        rows[20]["state"] = "Z"
        with self.assertRaisesRegex(ValueError, "dead"):
            M.topology(rows, claim, 40)

    def test_pure_topology_foreign_run_and_ancestry(self):
        rows, claim = self.topology_fixture()
        rows[30]["ppid"] = 30
        with self.assertRaisesRegex(ValueError, "cyclic"):
            M.topology(rows, claim, 40)
        rows, claim = self.topology_fixture()
        rows[30]["uid"] = os.getuid() + 1
        with self.assertRaisesRegex(ValueError, "escapes"):
            M.topology(rows, claim, 40)
