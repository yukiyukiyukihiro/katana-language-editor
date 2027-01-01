from contextlib import contextmanager
import json
from unittest.mock import patch
from . import acceptance as Acceptance, audit
from . import msrv_capture as Capture, msrv_capture_context as C
from . import msrv_files as F
from . import msrv_join as J, msrv_state as State


class AliasEdgeContract:
    def checked_frame(self, f):
        F.dump(f.frame / "msrv-plan.json", f.plan)
        self.raw(f, accepted=False)
        F.dump(f.frame / "acceptance.json", {"unit": "not SDK acceptance"})
        guard, local = Acceptance.check_frame(f.frame)
        self.assertIs(guard, f.guard)
        return local

    def final_frame(self, f, frozen, local):
        self.assertEqual(frozen, {**local, **f.inputs, **F.inventory(
            [f.frame / name for name in ("msrv-plan.json", "audit.json", "generation-attempt-consumed.json",
             "metadata-generation-started.json", "msrv-source-seal.json")] +
            [f.path / name for name in ("source-paths.sorted.nul", "source.sha256", "generated-output-seal.json",
             "fresh-start.json", "edit-freeze-lease.json")] + list(f.rawdir.iterdir()))})
        F.seal(f.frame / "raw-metadata-seal.json", frozen, schema="kle-sdk-raw-metadata-seal-v1")
        final = Acceptance.final_files(f.frame)
        return final

    def assert_additions(self, f, frozen, final):
        additions = F.inventory([f.frame / "acceptance.json", f.frame / "raw-metadata-seal.json",
                                 f.path / "startup-ready-receipt.json"])
        self.assertEqual(final, {**frozen, **additions})

    @contextmanager
    def raw_attempt(self, f, kind):
        f.plan["unknown_msrv"] = []
        (f.frame / "msrv-source-seal.json").rename(f.path / "initial-source-seal.json")
        def bootstrap(frame, *, _alias=False):
            self.assertTrue(_alias)
            return Acceptance.check_frame(frame)
        def run_raw(frame, bound):
            self.assertEqual(bound, f.bound)
            raw = self.raw(f, accepted=True)
            if kind != "unchanged":
                self.mutate(f, kind)
            return raw
        real_verify = State.verify
        def verify(raw, plan, capture, bound, *, frame):
            self.assertEqual(frame, f.frame)
            self.assertIsNone(capture)
            return real_verify(raw, plan, capture, bound, frame=frame)
        with patch.object(Acceptance, "bootstrap_collect", side_effect=bootstrap), patch.object(
                Acceptance, "derive_plan", return_value=f.plan), patch.object(
                Acceptance, "run_raw", side_effect=run_raw), patch.object(
                Acceptance, "raw_argv", return_value=["unit-raw-audit"]), patch.object(
                State.P, "validate"), patch.object(State, "verify", side_effect=verify), patch.object(
                Capture, "capture", side_effect=AssertionError("raw accepted must not capture")) as producer:
            yield producer

    def assert_final_files(self, f, kind):
        F.dump(f.frame / "msrv-plan.json", f.plan)
        self.raw(f, accepted=False)
        F.dump(f.frame / "acceptance.json", {"unit": True})
        F.seal(f.frame / "raw-metadata-seal.json", Acceptance.complete_freeze(f.frame, f.bound),
               schema="kle-sdk-raw-metadata-seal-v1")
        reason = self.mutate(f, kind)
        with self.assertRaisesRegex(ValueError, reason):
            Acceptance.final_files(f.frame)

    def capture_final_files(self, f):
        F.dump(f.frame / "msrv-plan.json", f.plan)
        self.raw(f, accepted=False)
        F.dump(f.frame / "acceptance.json", {"unit": "not SDK acceptance"})
        frozen = Acceptance.complete_freeze(f.frame, f.bound)
        F.seal(f.frame / "raw-metadata-seal.json", frozen, schema="kle-sdk-raw-metadata-seal-v1")
        before, after = f.path / "ordinary-before.rs", f.path / "ordinary-after.rs"
        F.write(before, b"before member")
        F.write(after, b"after member")
        F.dump(f.frame / "msrv-capture.json", {"files_before": F.inventory([before]),
               "files_after": F.inventory([after]), "unit": "outer producer envelope only"})
        # 別責務のnonce/resource承認だけを代替し、final_filesの各member取込みは実処理。
        with patch.object(Acceptance, "producer_manifest", return_value={}) as outer_producer:
            final = Acceptance.final_files(f.frame)
        outer_producer.assert_called_once_with(f.frame)
        additions = F.inventory([before, after, f.frame / "msrv-capture.json", f.frame / "acceptance.json",
                                 f.frame / "raw-metadata-seal.json", f.path / "startup-ready-receipt.json"])
        self.assertEqual(final, {**frozen, **additions})
        return final

    def assert_state_join(self, f, kind):
        class DownstreamCompilerUnitBoundary(Exception):
            pass
        F.dump(f.frame / "msrv-plan.json", f.plan)
        raw = self.raw(f, accepted=False)
        frozen = Acceptance.complete_freeze(f.frame, f.bound)
        sources, ancillary, files, checksums = C.plan_source_observations(f.plan, frozen, frame=f.frame)
        child = f.path / "join-child"
        child.mkdir()
        capture = {"schema": "kle-sdk-msrv-capture-v1", "binding": f.bound,
                   "plan_sha256": F.canonical(f.plan), "completed": True, "exit_code": 0,
                   "sources": sources, "ancillary_sources": ancillary, "checksum_observations": checksums,
                   "files_before": {**frozen, **files}, "files_after": {**frozen, **files},
                   "child": {"path": str(child), "created_empty": True, "exclusive": True, "owned": True},
                   "cwd": str(f.path), "stdout": raw["stdout"], "stderr": raw["stderr"]}
        # Stateの通常pre/post hash検査を通してから、実joinのGit再導出で拒否させる。
        if kind != "unchanged":
            reason = self.mutate(f, kind)
            capture["files_before"] = F.inventory(capture["files_before"])
            capture["files_after"] = dict(capture["files_before"])
        with patch.object(State.P, "validate"), patch.object(J, "toolchain"), patch.object(
                J.M, "jsonl", side_effect=DownstreamCompilerUnitBoundary("after actual source joins")):
            if kind == "unchanged":
                with self.assertRaises(DownstreamCompilerUnitBoundary):
                    State.verify(raw, f.plan, capture, f.bound, frame=f.frame)
            else:
                result = State.verify(raw, f.plan, capture, f.bound, frame=f.frame)
                self.assertEqual(result["state"], "pending")
                self.assertEqual(result["errors"], [reason.removeprefix("^").removesuffix("$")])
