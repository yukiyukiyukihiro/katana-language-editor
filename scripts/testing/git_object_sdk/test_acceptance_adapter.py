"""Finite synthetic evidence tests, not build or live guard success."""

from copy import deepcopy
import hashlib
import json
import os
from pathlib import Path
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

from . import acceptance as A, msrv_files as F, msrv_adapter as M
from . import msrv_git as Git, msrv_cleanup as Cleanup
from . import msrv_capture as Producer, msrv_capture_io as IO
from . import msrv_plan as Plan, generation as G, contract as K, evidence as E

from .prefixedsupport.normal_entry_fixtures import DATA, RESOURCES, module_fixture


def setUpModule():
    global RUN, ROOT, GUARD, FIXTURE
    FIXTURE = module_fixture(__file__, guard=True)
    RUN, ROOT, GUARD = FIXTURE.run, FIXTURE.root, FIXTURE.guard


class Case(unittest.TestCase):
    def setUp(self):
        self.path = Path(tempfile.mkdtemp(prefix=self._testMethodName + "-", dir=RUN / "scratch"))

    def file(self, name, raw=b"fixture\x00raw\xff"):
        path = self.path / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(raw)
        return path


class RawTests(Case):
    def fixture(self, pending=True):
        source = self.file("source.rs")
        self.inputs = F.inventory([source])
        self.bound = {"run_id": "finite-run"}
        self.plan = {"contract_id": "finite", "target": "native",
                     "unknown_msrv": ["sdk@1.0.0:metadata"] if pending else []}
        self.report = {"schema": "kle-sdk-audit-result-v1", "errors": [], "input_sha256": self.inputs,
                       "target": "native", "contract_id": "finite", "status": "pending" if pending else "pass",
                       "ok": not pending, "unknown_msrv": self.plan["unknown_msrv"][:]}
        self.argv = A.raw_argv(self.path)
        self.raw = {"binding": self.bound, "argv": self.argv, "completed": True, "exit_code": 1 if pending else 0,
                    "stdout": F.descriptor(self.file("stdout")), "stderr": F.descriptor(self.file("stderr")),
                    "report": F.dump(self.path / "audit.json", self.report)}

    def classify(self):
        return A.classify(self.raw, self.plan, self.bound, self.inputs, self.argv)

    def rewrite_report(self):
        Path(self.raw["report"]["path"]).write_text(json.dumps(self.report))
        self.raw["report"] = F.descriptor(self.path / "audit.json")

    def test_pending_exact_unknown(self):
        self.fixture()
        self.assertEqual(self.classify(), "awaiting_msrv")

    def test_raw_pass_separate(self):
        self.fixture(False)
        self.assertEqual(self.classify(), "accepted")

    def test_exit_matrix_rejected(self):
        self.fixture()
        for code in (0, 2, -15, True, False, "1", None):
            with self.subTest(exit=code):
                self.raw["exit_code"] = code
                with self.assertRaises(ValueError):
                    self.classify()

    def test_generic_error_not_pending(self):
        self.fixture()
        self.report["errors"] = ["ordinary failure"]
        self.rewrite_report()
        with self.assertRaises(ValueError):
            self.classify()

    def test_incomplete_not_pending(self):
        self.fixture()
        self.raw["completed"] = False
        with self.assertRaises(ValueError):
            self.classify()

    def test_unknown_matrices_rejected(self):
        self.fixture()
        for unknown in ([], ["other:metadata"], ["sdk@1.0.0:metadata"] * 2, None):
            with self.subTest(unknown=unknown):
                self.report["unknown_msrv"] = unknown
                self.rewrite_report()
                with self.assertRaises(ValueError):
                    self.classify()

    def test_input_subset_not_trusted(self):
        self.fixture()
        self.report["input_sha256"] = {}
        self.rewrite_report()
        with self.assertRaisesRegex(ValueError, "source set"):
            self.classify()

    def test_input_superset_not_trusted(self):
        self.fixture()
        self.report["input_sha256"][str(self.file("extra"))] = "a" * 64
        self.rewrite_report()
        with self.assertRaises(ValueError):
            self.classify()

    def test_raw_and_source_tamper_rejected(self):
        self.fixture()
        Path(self.raw["stdout"]["path"]).write_bytes(b"changed")
        with self.assertRaises(ValueError):
            self.classify()

    def test_source_postflight_tamper(self):
        self.fixture()
        Path(next(iter(self.inputs))).write_bytes(b"changed")
        with self.assertRaises(ValueError):
            self.classify()

    def test_other_run_rejected(self):
        self.fixture()
        self.raw["binding"] = {"run_id": "other"}
        with self.assertRaises(ValueError):
            self.classify()

    def test_command_extension_rejected(self):
        self.fixture()
        self.raw["argv"] = self.argv + ["--skip"]
        with self.assertRaises(ValueError):
            self.classify()

    def test_real_fixed_cli_exit_and_raw_bytes(self):
        frame = self.path / "frame"
        frame.mkdir()
        interpreter = A.PYTHON if sys.platform == "darwin" else sys.executable
        with patch.object(A, "PYTHON", interpreter):
            receipt = A.run_raw(frame, {"run_id": "finite"})
            self.assertIs(type(receipt["exit_code"]), int)
            self.assertEqual(receipt["exit_code"], 1)
            self.assertEqual(receipt["argv"], A.raw_argv(frame))
            self.assertIsNone(receipt["report"])
            self.assertTrue(F.receipt(receipt["stderr"]))
            self.assertEqual(F.receipt(receipt["stdout"]), b"")
            with self.assertRaises(FileExistsError):
                A.run_raw(frame, {})


class FileTests(Case):
    def test_raw_bytes_hash(self):
        file = self.file("bytes")
        descriptor = F.descriptor(file)
        self.assertEqual(F.receipt(descriptor), b"fixture\x00raw\xff")

    def test_duplicate_json_rejected(self):
        with self.assertRaises(ValueError):
            F.load(self.file("bad.json", b'{"a":1,"a":2}'))

    def test_nonfinite_json_rejected(self):
        with self.assertRaises(ValueError):
            F.load(self.file("bad.json", b'{"a":NaN}'))

    def test_symlink_rejected(self):
        target = self.file("target")
        alias = self.path / "alias"
        alias.symlink_to(target)
        with self.assertRaises(ValueError):
            F.read(alias)

    def test_exclusive_write(self):
        path = self.path / "exclusive"
        F.write(path, b"first")
        with self.assertRaises(FileExistsError):
            F.write(path, b"second")
        self.assertEqual(F.read(path), b"first")

    def test_final_seal_no_self_cycle(self):
        path = self.path / "seal.json"
        required = F.inventory([self.file("evidence")])
        F.seal(path, required)
        F.verify_seal(path, required)
        with self.assertRaises(ValueError):
            F.seal(self.path / "other.json", {str(self.path / "other.json"): "a" * 64})

    def test_missing_extra_and_mutated_seal(self):
        path = self.path / "seal.json"
        required = F.inventory([self.file("evidence")])
        F.seal(path, required)
        for case, value in (("missing", {}), ("extra", {**required, str(self.path / "extra"): "a" * 64})):
            with self.subTest(case=case):
                with self.assertRaises(ValueError):
                    F.verify_seal(path, value)
        Path(next(iter(required))).write_bytes(b"changed")
        with self.assertRaises(ValueError):
            F.verify_seal(path, required)

    def test_duplicate_conflicting_descriptor(self):
        with self.assertRaises(ValueError):
            F.merge({"same": "a"}, {"same": "b"})

    def test_transitive_raw_closure_not_only_top_json(self):
        raw = F.descriptor(self.file("raw"))
        inner = F.dump(self.path / "inner.json", {"raw": raw})
        outer = F.dump(self.path / "outer.json", {"inner": inner})
        closure = F.closure(outer, within=self.path)
        self.assertEqual(set(closure), {raw["path"], inner["path"], outer["path"]})
        self.assertEqual(closure, IO.receipt_closure(outer, self.path))

    def test_unrelated_json_is_raw_source_not_descriptor(self):
        ordinary = self.file("source.json", b"not JSON; raw source bytes")
        source = F.inventory([ordinary])
        self.assertEqual(F.closure({"source_files": source}), {})

    def test_foreign_frame_receipt_rejected(self):
        inner = self.path / "inside"
        inner.mkdir()
        raw = F.descriptor(self.file("outside.raw"))
        with self.assertRaises(ValueError):
            F.closure(raw, within=inner)

    def test_source_inventory_os_error_is_not_silently_skipped(self):
        hidden = self.path / "hidden"
        hidden.mkdir()
        (hidden / "unreadable.rs").write_bytes(b"hidden source")
        hidden.chmod(0)
        try:
            with self.assertRaises(PermissionError):
                F.tree_files(self.path)
        finally:
            hidden.chmod(0o700)

    def source_fixture(self):
        repo, output = self.path / "repo", self.path / "repo/attempt"
        helper = output / "frame/controller/source_freeze.py"
        helper.parent.mkdir(parents=True)
        helper.write_bytes(b"helper")
        source = repo / "src/module.rs"
        source.parent.mkdir()
        source.write_bytes(b"module")
        names = [b"src/module.rs"]
        (output / "source-paths.sorted.nul").write_bytes(b"\0".join(names) + b"\0")
        (output / "source.sha256").write_text(F.sha(source) + "  src/module.rs\n" + F.sha(helper) + "  " + str(helper) + "\n")
        return repo, output, source, helper

    def test_all_local_map_from_nul_and_native_hashes(self):
        repo, output, source, helper = self.source_fixture()
        self.assertEqual(F.root_sources(repo, output), F.inventory([source, helper]))

    def test_metadata_snapshot_does_not_replace_all_source(self):
        repo, output, source, helper = self.source_fixture()
        source.write_bytes(b"changed module, metadata snapshot unchanged")
        with self.assertRaises(ValueError):
            F.root_sources(repo, output)

    def test_source_duplicate_missing_extra_rejected(self):
        repo, output, source, helper = self.source_fixture()
        original = (output / "source.sha256").read_bytes()
        for case, value in (("duplicate", original + original), ("missing", original.splitlines(keepends=True)[0]),
                            ("extra", original + b"a" * 64 + b"  extra\n")):
            (output / "source.sha256").write_bytes(value)
            with self.subTest(case=case):
                with self.assertRaises(ValueError):
                    F.root_sources(repo, output)

    def test_source_nul_unsorted_duplicate_rejected(self):
        repo, output, source, helper = self.source_fixture()
        for value in (b"src/module.rs", b"src/module.rs\0src/module.rs\0", b"z\0a\0"):
            (output / "source-paths.sorted.nul").write_bytes(value)
            with self.subTest(value=value):
                with self.assertRaises(ValueError):
                    F.root_sources(repo, output)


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


class GitTests(Case):
    def fixture(self):
        self.source = self.path / "package"
        self.source.mkdir()
        self.manifest = self.source / "Cargo.toml"
        self.manifest.write_bytes(b"[package]\nname='finite'\n")
        blob = b"blob " + str(self.manifest.stat().st_size).encode() + b"\0" + self.manifest.read_bytes()
        self.blob_oid = hashlib.sha1(blob).digest()
        self.objects = {}
        def obj(kind, payload):
            raw = kind.encode() + b" " + str(len(payload)).encode() + b"\0" + payload
            oid = hashlib.sha1(raw).hexdigest()
            self.objects[oid] = F.descriptor(self.file(oid + ".gitobj", raw))
            return oid
        tree = obj("tree", b"100644 Cargo.toml\0" + self.blob_oid)
        commit = obj("commit", b"tree " + tree.encode() + b"\nauthor finite\n\nfinite\n")
        self.record = {"revision": commit, "package_path": ".", "objects": self.objects}

    def test_exact_pinned_object_and_complete_package_tree(self):
        self.fixture()
        self.assertEqual(Git.package_tree(self.record, self.source), F.inventory([self.manifest]))

    def test_git_blob_bytes_mismatch(self):
        self.fixture()
        self.manifest.write_bytes(b"changed")
        with self.assertRaises(ValueError):
            Git.package_tree(self.record, self.source)

    def test_git_extra_untracked_file_rejected(self):
        self.fixture()
        (self.source / "untracked.rs").write_bytes(b"untracked")
        with self.assertRaises(ValueError):
            Git.package_tree(self.record, self.source)

    def test_git_revision_or_object_tamper_rejected(self):
        self.fixture()
        self.record["revision"] = "f" * 40
        with self.assertRaises(KeyError):
            Git.package_tree(self.record, self.source)

    def test_git_symlink_source_rejected(self):
        self.fixture()
        extra = self.source / "link.rs"
        extra.symlink_to(self.manifest)
        with self.assertRaises(ValueError):
            Git.package_tree(self.record, self.source)

    def test_git_executable_mode_mismatch(self):
        self.fixture()
        self.manifest.chmod(0o700)
        with self.assertRaises(ValueError):
            Git.package_tree(self.record, self.source)

    def test_git_path_escape_rejected(self):
        self.fixture()
        self.record["package_path"] = "../escape"
        with self.assertRaises(ValueError):
            Git.package_tree(self.record, self.source)

    def test_git_missing_object_not_hash_receipt_success(self):
        self.fixture()
        self.objects[self.record["revision"]]["sha256"] = "a" * 64
        with self.assertRaises(ValueError):
            Git.package_tree(self.record, self.source)


class ControllerTests(Case):
    def manifest_fixture(self):
        directory = self.path / "adapter-checkpoints"
        directory.mkdir()
        raw = F.descriptor(self.file("nested.raw"))
        sample = F.dump(self.path / "sample.json", {"raw": raw})
        resource = F.dump(self.path / "resource.json", {"initial_sample": sample,
                         "latest_sample": sample, "foreign_observation": sample})
        own = [{"phase": "one", "observed": {"resource_receipt": resource}}]
        F.dump(directory / "0.json", own[0])
        nonce = F.dump(self.path / "nonce.json", {"nonce": "a" * 32, "frame_id": "f", "run_id": "r"})
        consumed = {"nonce": "a" * 32, "receipt": nonce}
        F.dump(directory / "nonce-consumed.json", consumed)
        required = F.closure(own, within=self.path.parent)
        F.merge(required, F.closure(consumed, within=self.path.parent))
        manifest = {"guard_observations": own, "nonce_receipt": consumed,
                    "files": dict(required), "guard_receipt_files": dict(required), "seal_required": True}
        destination = self.path / "msrv-capture/producer-manifest.json"
        destination.parent.mkdir()
        F.dump(destination, manifest)
        return destination, manifest, required, raw

    def test_copied_root_fixed_attempt_mapping(self):
        frame = ROOT / A.FUTURE / "frame"
        self.assertEqual(A.fixed(frame), frame.parent)
        for other in (ROOT / "old/frame", ROOT / "tmp/acceptance/sdk-dual-graph-fresh-controller-20261023-attempt-01/frame"):
            with self.assertRaises(ValueError):
                A.fixed(other)

    def test_controller_private_copy_exact_eight(self):
        output = FIXTURE.output
        expected = set(A.A.CONTROLLERS)
        self.assertEqual(len(expected), 10)
        self.assertEqual(expected, set(GUARD.CONTROLLERS) | {"frame_guard.py"})
        self.assertEqual({p.name for p in (output / "controller").iterdir()}, expected)
        for name in expected:
            self.assertEqual(F.sha(output / "controller" / name), F.sha(output / "frame/controller" / name))
        GUARD.verify_live_controller(output / "frame")

    def test_copied_root_guard_preserves_source17(self):
        frame = FIXTURE.frame
        values = GUARD.verify(frame, FIXTURE.guard_root)
        freeze = F.load(frame / "freeze.json")
        self.assertEqual(freeze["source17"], K.load_contract()["manifest17_after"])
        self.assertEqual(len(freeze["source17"]), 17)
        self.assertGreater(len(values), 17)

    def test_frame_copy_mutation_rejected(self):
        path = FIXTURE.frame / "controller/phase.sh"
        original = path.read_bytes()
        try:
            path.write_bytes(original + b"# fixture mutation\n")
            with self.assertRaises(ValueError):
                GUARD.verify_live_controller(path.parent.parent)
        finally:
            path.write_bytes(original)

    def test_preissued_run_is_once_and_still_generation_bound(self):
        run_id = GUARD.consume_attempt(self.path, FIXTURE.guard_root)
        self.assertEqual(len(run_id), 32)
        GUARD.verify_consumed_attempt(self.path, FIXTURE.guard_root, {"run_id": run_id})
        with self.assertRaises(FileExistsError):
            GUARD.consume_attempt(self.path, FIXTURE.guard_root)
        with self.assertRaises(ValueError):
            GUARD.verify_consumed_attempt(self.path, FIXTURE.guard_root, {"run_id": "f" * 32})

    def test_no_new_group_or_wrapper_or_skip_entry(self):
        import inspect
        text = inspect.getsource(A.main)
        self.assertEqual(text.count("add_argument("), 1)
        self.assertIn('"--frame"', text)
        stages = (FIXTURE.output / "controller/stages.sh").read_text()
        self.assertIn("git_object_sdk.acceptance --frame", stages)
        self.assertNotIn("git_object_sdk.audit --frame", stages)
        self.assertIn("return \"$acceptance_result\"", stages)

    def test_original_limits_and_all_postflight_preserved(self):
        text = (FIXTURE.output / "controller/run.sh").read_text()
        for token in ("--seconds 600", "12582912", "6291456", "--kill-after=10s", "0.5s lsof",
                      "sleep 1", "remaining-stage-group.txt", "snapshot after", "assert_snapshot after",
                      "verify-output", "verify-acceptance", "postflight-owned", "owned-descendants-unreaped-pending"):
            self.assertIn(token, text)
        self.assertNotIn("kill -KILL -", text)
        self.assertNotIn('kill -TERM "$stage_pid"', text)
        guard_text = (FIXTURE.output / "controller/frame_guard.py").read_text()
        self.assertIn('args.operation == "bootstrap-owned"', guard_text)
        owned = (FIXTURE.output / "controller/owned_control.py").read_text()
        self.assertIn('timer["ppid"] != watcher["pid"]', owned)
        self.assertIn('identity(rows[claim["timeout"]["pid"]]) != claim["timeout"]', owned)
        self.assertIn('claim["watcher"]["pid"] != os.getppid()', owned)
        self.assertNotIn("os.killpg(", owned)
        self.assertNotIn('add_argument("--sample-id"', guard_text)

    def test_ready_precedes_cargo_and_no_additional_timeout_group(self):
        text = (FIXTURE.output / "controller/stages.sh").read_text()
        self.assertLess(text.index('"$guard" wait-ready'), text.index("\nstage sdk-metadata-generation"))
        candidate = (FIXTURE.output / "controller/run.sh").read_text()
        old = F.read(DATA / "original-run.sh.data").decode()
        self.assertEqual(candidate.count("gtimeout --kill-after"), old.count("gtimeout --kill-after"))
        anchor = (FIXTURE.output / "controller/anchor.sh").read_text()
        self.assertIn('source "$frame/controller/anchor.sh"', text)
        self.assertIn("trap '' INT TERM", anchor)
        self.assertIn('complete --output "$KLE_GATE_OUTPUT"', anchor)
        self.assertIn('while :; do sleep 1; done', anchor)
        owned = (FIXTURE.output / "controller/owned_control.py").read_text()
        for guarantee in ('ack["nonce"] != claim["nonce"]', 'ack["completion_sha256"] != checksum',
                          'if members != allowed:', 'if code == 0 and', 'claim["anchor"]'):
            self.assertIn(guarantee, owned)

    def test_producer_manifest_missing_receipts_rejected(self):
        (self.path / "msrv-capture").mkdir()
        F.dump(self.path / "msrv-capture/producer-manifest.json", {"guard_observations": []})
        (self.path / "adapter-checkpoints").mkdir()
        with self.assertRaises(ValueError):
            A.producer_manifest(self.path)

    def test_producer_manifest_transitive_raw_and_nonce_exact(self):
        destination, manifest, required, raw = self.manifest_fixture()
        self.assertEqual(A.producer_manifest(self.path), required)

    def test_producer_manifest_nested_raw_omission_rejected(self):
        destination, manifest, required, raw = self.manifest_fixture()
        manifest["files"].pop(raw["path"])
        destination.write_text(json.dumps(manifest))
        with self.assertRaises(ValueError):
            A.producer_manifest(self.path)

    def test_producer_manifest_observation_order_and_nonce_rejected(self):
        destination, manifest, required, raw = self.manifest_fixture()
        original = deepcopy(manifest)
        for field, value in (("guard_observations", []), ("nonce_receipt", {}), ("seal_required", False)):
            manifest = deepcopy(original)
            manifest[field] = value
            destination.write_text(json.dumps(manifest))
            with self.subTest(field=field):
                with self.assertRaises(ValueError):
                    A.producer_manifest(self.path)

    def test_additive_source_seal_binds_original_root_and_git_maps(self):
        output, frame = self.path / "attempt", self.path / "attempt/frame"
        frame.mkdir(parents=True)
        (output / "source-paths.sorted.nul").write_bytes(b"src.rs\0")
        (output / "source.sha256").write_bytes(b"original root freeze raw bytes\n")
        F.dump(output / "generated-output-seal.json", {"metadata": "frozen"})
        local = F.inventory([self.file("local.rs"), self.file("cargo-git/module.rs")])
        value = A.source_seal_value(frame, local)
        self.assertEqual(value["files"], local)
        self.assertEqual(value["root_source_hashes"]["sha256"], F.sha(output / "source.sha256"))
        descriptor = F.dump(frame / "msrv-source-seal.json", value)
        self.assertNotIn(descriptor["path"], value["files"])
        self.assertNotEqual(descriptor["sha256"], F.canonical(local))

    def test_frozen_nice_gate(self):
        for value in (0, 18, None, True, "19"):
            with self.subTest(value=value):
                with self.assertRaises(ValueError):
                    GUARD.require_niceness(value)
        GUARD.require_niceness(19)

    def test_saved_plan_75_11_and_smallvec_simultaneous_features(self):
        # 元の実graphとbyte一致するpackage resourceを直接読む。
        saved = RESOURCES
        bound = {name: "a" * 64 if name.endswith("sha256") else name for name in Plan.BINDING}
        paths = [saved / name for name in ("metadata-full.json", "metadata.json", "after.toml", "target-cfg.txt")]
        before = F.inventory(paths)
        plan = Plan.build(F.load(paths[0]), F.load(paths[1]), E.lock_packages(paths[2]), K.load_contract(),
                          Plan.NATIVE, F.read(paths[3]).decode(), bound)
        self.assertEqual(len({u["package_id"] for u in plan["units"]}), 75)
        self.assertEqual(len(plan["unknown_msrv"]), 11)
        self.assertEqual(next(u for u in plan["units"] if u["name"] == "smallvec")["features"],
                         ["const_generics", "const_new", "serde", "union", "write"])
        self.assertTrue(any(u["source"] and u["source"].startswith("git+") for u in plan["ancillary_catalog"]))
        self.assertEqual(before, F.inventory(paths))

    def test_incomplete_reap_explicit_pending_without_kill_authority(self):
        pid = os.getppid()
        watcher = {"pid": pid, "uid": os.getuid(), "start": "fixed", "ppid": 1, "pgid": 10, "name": "bash"}
        claim = {"watcher_pid": pid, "owned_pgid": 20,
                 "process_identities": {str(pid): {k: watcher[k] for k in ("start", "uid", "ppid", "pgid", "name")}}}
        orphan = {"pid": 333, "pgid": 20, "name": "rustc"}
        result = Cleanup.group_state({pid: watcher, 333: orphan}, claim)
        self.assertEqual(result["state"], "pending")
        self.assertFalse(result["additional_kill_performed"])
        self.assertEqual(Cleanup.group_state({pid: watcher}, claim)["state"], "done")

    def test_reused_watcher_not_cleanup_authority(self):
        pid = os.getppid()
        with self.assertRaises(ValueError):
            Cleanup.group_state({pid: {"pid": pid, "uid": os.getuid(), "start": "new", "ppid": 1,
                                      "pgid": 10, "name": "bash"}},
                                {"watcher_pid": pid, "owned_pgid": 20, "process_identities": {str(pid): {}}})

    def test_owned_stage_parser_and_stage_order(self):
        name = GUARD.OWNER_TEST_NAME

        def log(result, passed, failed=0, ignored=0, measured=0, filtered=700, elapsed="0.37", running=1):
            return (f"running {running} test\n"
                    f"test {name} ... {result}\n"
                    f"test result: ok. {passed} passed; {failed} failed; {ignored} ignored; "
                    f"{measured} measured; {filtered} filtered out; finished in {elapsed}s\n")

        path = self.file("owner-stage.log")
        path.write_text(log("ok", 1))
        GUARD.verify_owner_stage_log(path)
        path.write_text(log("ok", 1, filtered=0, elapsed="0.00"))
        GUARD.verify_owner_stage_log(path)
        rejected = (
            "",
            log("ok", 0, filtered=0, running=0),
            log("ok", 1).replace(name, name + "_typo"),
            log("ok", 1).replace(f"test {name} ... ok\n", f"test {name} ... ok\ntest other::case ... ok\n"),
            log("FAILED", 0, failed=1),
            log("ignored", 0, ignored=1),
            log("ok", 1, measured=1),
            log("ok", 1, elapsed="nan"),
            log("ok", 1).replace("; finished in 0.37s", ""),
        )
        for content in rejected:
            path.write_text(content)
            with self.assertRaises(ValueError):
                GUARD.verify_owner_stage_log(path)
        stages = (Path(__file__).parent / "controller/stages.sh").read_text()
        ordered = ("stage storybook-strict-clippy", "stage tab-group-owner-regression", "stage rendered-root-test")
        self.assertLess(stages.index(ordered[0]), stages.index(ordered[1]))
        self.assertLess(stages.index(ordered[1]), stages.index(ordered[2]))
        self.assertLess(stages.index("verify-owner-stage --frame"), stages.index("printf '%s\\n' \"$result\""))
