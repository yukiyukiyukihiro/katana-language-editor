"""Finite synthetic evidence tests, not build or live guard success."""

import json
import os

from .. import acceptance as A, msrv_files as F
from .. import contract as K


def copied_root_fixed_attempt_mapping(self, fixture):
    frame = fixture.root / A.FUTURE / "frame"
    self.assertEqual(A.fixed(frame), frame.parent)
    for other in (fixture.root / "old/frame", fixture.root / "tmp/acceptance/sdk-dual-graph-fresh-controller-20261023-attempt-01/frame"):
        with self.assertRaises(ValueError):
            A.fixed(other)


def controller_private_copy_exact_eight(self, fixture):
    output = fixture.output
    expected = set(A.A.CONTROLLERS)
    self.assertEqual(len(expected), 10)
    self.assertEqual(expected, set(fixture.guard.CONTROLLERS) | {"frame_guard.py"})
    self.assertEqual({p.name for p in (output / "controller").iterdir()}, expected)
    for name in expected:
        self.assertEqual(F.sha(output / "controller" / name), F.sha(output / "frame/controller" / name))
    fixture.guard.verify_live_controller(output / "frame")


def copied_root_guard_preserves_source17(self, fixture):
    frame = fixture.frame
    values = fixture.guard.verify(frame, fixture.guard_root)
    freeze = F.load(frame / "freeze.json")
    self.assertEqual(freeze["source17"], K.load_contract()["manifest17_after"])
    self.assertEqual(len(freeze["source17"]), 17)
    self.assertGreater(len(values), 17)


def frame_copy_mutation_rejected(self, fixture):
    path = fixture.frame / "controller/phase.sh"
    original = path.read_bytes()
    try:
        path.write_bytes(original + b"# fixture mutation\n")
        with self.assertRaises(ValueError):
            fixture.guard.verify_live_controller(path.parent.parent)
    finally:
        path.write_bytes(original)


def preissued_run_is_once_and_still_generation_bound(self, fixture):
    run_id = fixture.guard.consume_attempt(self.path, fixture.guard_root)
    self.assertEqual(len(run_id), 32)
    fixture.guard.verify_consumed_attempt(self.path, fixture.guard_root, {"run_id": run_id})
    with self.assertRaises(FileExistsError):
        fixture.guard.consume_attempt(self.path, fixture.guard_root)
    with self.assertRaises(ValueError):
        fixture.guard.verify_consumed_attempt(self.path, fixture.guard_root, {"run_id": "f" * 32})


def no_new_group_or_wrapper_or_skip_entry(self, fixture):
    import inspect
    text = inspect.getsource(A.main)
    self.assertEqual(text.count("add_argument("), 1)
    self.assertIn('"--frame"', text)
    stages = (fixture.output / "controller/stages.sh").read_text()
    self.assertIn("git_object_sdk.acceptance --frame", stages)
    self.assertNotIn("git_object_sdk.audit --frame", stages)
    self.assertIn("return \"$acceptance_result\"", stages)


def original_limits_and_all_postflight_preserved(self, fixture):
    text = (fixture.output / "controller/run.sh").read_text()
    for token in ("--seconds 600", "12582912", "6291456", "--kill-after=10s", "0.5s lsof",
                  "sleep 1", "remaining-stage-group.txt", "snapshot after", "assert_snapshot after",
                  "verify-output", "verify-acceptance", "postflight-owned", "owned-descendants-unreaped-pending"):
        self.assertIn(token, text)
    self.assertNotIn("kill -KILL -", text)
    self.assertNotIn('kill -TERM "$stage_pid"', text)
    guard_text = (fixture.output / "controller/frame_guard.py").read_text()
    self.assertIn('args.operation == "bootstrap-owned"', guard_text)
    owned = (fixture.output / "controller/owned_control.py").read_text()
    self.assertIn('timer["ppid"] != watcher["pid"]', owned)
    self.assertIn('identity(rows[claim["timeout"]["pid"]]) != claim["timeout"]', owned)
    self.assertIn('claim["watcher"]["pid"] != os.getppid()', owned)
    self.assertNotIn("os.killpg(", owned)
    self.assertNotIn('add_argument("--sample-id"', guard_text)


def ready_precedes_cargo_and_no_additional_timeout_group(self, fixture):
    text = (fixture.output / "controller/stages.sh").read_text()
    self.assertLess(text.index('"$guard" wait-ready'), text.index("\nstage sdk-metadata-generation"))
    candidate = (fixture.output / "controller/run.sh").read_text()
    old = fixture.original_run.decode()
    self.assertEqual(candidate.count("gtimeout --kill-after"), old.count("gtimeout --kill-after"))
    anchor = (fixture.output / "controller/anchor.sh").read_text()
    self.assertIn('source "$frame/controller/anchor.sh"', text)
    self.assertIn("trap '' INT TERM", anchor)
    self.assertIn('complete --output "$KLE_GATE_OUTPUT"', anchor)
    self.assertIn('while :; do sleep 1; done', anchor)
    owned = (fixture.output / "controller/owned_control.py").read_text()
    for guarantee in ('ack["nonce"] != claim["nonce"]', 'ack["completion_sha256"] != checksum',
                      'if members != allowed:', 'if code == 0 and', 'claim["anchor"]'):
        self.assertIn(guarantee, owned)
