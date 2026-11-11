"""Synthetic finite regression tests; real files and small Python children only."""

import copy
import io
import importlib
import json
import os
from pathlib import Path
import signal
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

from . import msrv_capture as P
from . import msrv_capture_context as C
from . import msrv_capture_io as IO


class RepairTests(unittest.TestCase):
    def setUp(self):
        scratch = Path(__file__).resolve().parents[3] / "tmp/acceptance/sdk-msrv-producer-normal-unit-port-20261023/scratch"
        scratch.mkdir(parents=True, exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(dir=scratch)
        self.root = Path(self.temp.name).resolve()

    def tearDown(self):
        self.temp.cleanup()

    def test_tree_walk_error_callback_rejects_oserror(self):
        error = PermissionError("synthetic walk denial")
        with patch.object(IO.os, "walk", return_value=iter(())) as walk:
            IO.tree_files(self.root)
            with self.assertRaisesRegex(PermissionError, "synthetic walk denial"):
                walk.call_args.kwargs["onerror"](error)

    def test_spawned_checkpoint_failure_persists_direct_reap_evidence(self):
        code = "import time; time.sleep(30)"
        argv = [sys.executable, "-I", "-S", "-B", "-c", code]
        secret = "do-not-copy-from-error-text"
        def checkpoint(phase):
            if phase == "spawned":
                raise RuntimeError(secret)
        with self.assertRaisesRegex(RuntimeError, secret):
            IO._capture_process(argv, {"PATH": "/usr/bin:/bin"}, self.root, self.root, checkpoint)
        receipt = IO.loads((self.root / "process.json").read_bytes())
        self.assertEqual(receipt["argv"], argv)
        self.assertIsInstance(receipt["pid"], int)
        self.assertEqual(receipt["pgid"], os.getpgrp())
        self.assertEqual(receipt["cwd"], str(self.root))
        self.assertEqual(receipt["exit_code"], -signal.SIGKILL)
        self.assertEqual(receipt["state"], "failed")
        self.assertEqual(receipt["reap_scope"], "direct-child")
        self.assertFalse(receipt["completed"])
        self.assertEqual(receipt["exception_type"], "RuntimeError")
        self.assertNotIn(secret, json.dumps(receipt))
        self.assertIsInstance(receipt["started_ns"], int)
        self.assertIsInstance(receipt["finished_ns"], int)
        self.assertLessEqual(receipt["started_ns"], receipt["finished_ns"])
        for name in ("stdout", "stderr"):
            self.assertEqual(receipt[name]["sha256"], IO.sha(receipt[name]["path"]))

    def test_getpgid_oserror_preserves_failure_provenance_and_reaps_child(self):
        """The child is real; only getpgid failure injection is a portable unit mock."""
        code = "import time; time.sleep(30)"
        argv = [sys.executable, "-I", "-S", "-B", "-c", code]
        injected = OSError("synthetic getpgid observation failure")
        with patch.object(IO.os, "getpgid", side_effect=injected):
            try:
                IO._capture_process(argv, {"PATH": "/usr/bin:/bin"}, self.root, self.root, lambda _: None)
            except OSError as error:
                self.assertIs(error, injected)
            else:
                self.fail("the original getpgid OSError must be re-raised")
        receipt = IO.loads((self.root / "process.json").read_bytes())
        self.assertEqual(receipt["argv"], argv)
        self.assertIs(type(receipt["pid"]), int)
        self.assertIsNone(receipt["pgid"])
        self.assertIs(type(receipt["exit_code"]), int)
        self.assertEqual(receipt["exit_code"], -signal.SIGKILL)
        self.assertFalse(receipt["completed"])
        self.assertEqual(receipt["state"], "failed")
        self.assertEqual(receipt["reap_scope"], "direct-child")
        self.assertEqual(receipt["failure_code"], "spawned-checkpoint-failed")
        self.assertEqual(receipt["exception_type"], "OSError")
        self.assertLessEqual(receipt["started_ns"], receipt["finished_ns"])
        for name in ("stdout", "stderr"):
            raw = Path(receipt[name]["path"])
            self.assertTrue(raw.is_file())
            self.assertEqual(receipt[name]["sha256"], IO.sha(raw))
        with self.assertRaises(ChildProcessError):
            os.waitpid(receipt["pid"], os.WNOHANG)

    def registry(self, name="demo"):
        root = self.root / ".cargo/registry/src/index" / (name + "-1.0.0")
        root.mkdir(parents=True)
        contents = {"Cargo.toml": b"manifest", "src/lib.rs": b"source", "nested/.cargo-ok": b"member"}
        for name, value in contents.items():
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(value)
        (root / ".cargo-ok").write_bytes(b"cargo marker")
        archive = self.root / ".cargo/registry/cache/index" / (root.name + ".crate")
        archive.parent.mkdir(parents=True, exist_ok=True)
        with tarfile.open(archive, "w:gz") as stream:
            for name, value in contents.items():
                member = tarfile.TarInfo(root.name + "/" + name)
                member.size = len(value)
                stream.addfile(member, io.BytesIO(value))
        unit = {"package_id": "registry#" + root.name, "name": root.name[:-6], "version": "1.0.0",
                "source": "registry+https://github.com/rust-lang/crates.io-index",
                "manifest_path": str(root / "Cargo.toml"), "checksum": IO.sha(archive),
                "target": {"src_path": str(root / "src/lib.rs")}}
        return root, archive, unit

    def test_checksum_absent_archive_matches(self):
        root, archive, unit = self.registry()
        with patch.object(C, "HOME", self.root):
            sources, files = C.source_observations([unit])
        self.assertEqual(set(sources), {unit["package_id"]})
        self.assertEqual(sources[unit["package_id"]]["archive"]["sha256"], unit["checksum"])
        self.assertEqual(C.checksum_observation(root), {"state": "absent"})
        self.assertNotIn(str(root / ".cargo-checksum.json"), files)
        self.assertEqual(len(sources[unit["package_id"]]["files"]), 3)
        self.assertIn(str(archive), files)

    def test_optional_checksum_present_strict_and_change(self):
        root, archive, unit = self.registry()
        inventory, _ = C.registry_inventory(root, archive, unit["checksum"])
        checksum = root / ".cargo-checksum.json"
        absent = C.checksum_observation(root)
        checksum.write_text(json.dumps({"package": unit["checksum"], "files": inventory}))
        before = C.checksum_observation(root)
        self.assertNotEqual(absent, before)
        self.assertEqual(before["state"], "present")
        self.assertEqual(C.registry_inventory(root, archive, unit["checksum"])[0], inventory)
        checksum.write_text(json.dumps({"package": "b" * 64, "files": inventory}))
        self.assertNotEqual(C.checksum_observation(root), before)
        with self.assertRaises(ValueError):
            C.registry_inventory(root, archive, unit["checksum"])

    def test_extra_extracted_file_rejected(self):
        root, archive, unit = self.registry()
        (root / "extra").write_bytes(b"extra")
        with self.assertRaises(ValueError):
            C.registry_inventory(root, archive, unit["checksum"])

    def test_missing_extracted_file_rejected(self):
        root, archive, unit = self.registry()
        (root / "src/lib.rs").rename(self.root / "moved")
        with self.assertRaises(ValueError):
            C.registry_inventory(root, archive, unit["checksum"])

    def test_source_hash_change_rejected(self):
        root, archive, unit = self.registry()
        (root / "src/lib.rs").write_bytes(b"changed")
        with self.assertRaises(ValueError):
            C.registry_inventory(root, archive, unit["checksum"])

    def test_archive_hash_change_rejected(self):
        root, archive, unit = self.registry()
        archive.write_bytes(b"not the locked archive")
        with self.assertRaises(ValueError):
            C.registry_inventory(root, archive, unit["checksum"])

    def test_checksum_symlink_is_not_absence(self):
        root, _, _ = self.registry()
        (root / ".cargo-checksum.json").symlink_to(root / "missing")
        with self.assertRaises(ValueError):
            C.checksum_observation(root)

    def test_checksum_malformed_extra_or_missing_key_rejected(self):
        root, archive, unit = self.registry()
        inventory, _ = C.registry_inventory(root, archive, unit["checksum"])
        for value in ("{", json.dumps({"files": inventory}),
                      json.dumps({"files": inventory, "package": unit["checksum"], "extra": 1}),
                      json.dumps({"files": {}, "package": unit["checksum"]})):
            (root / ".cargo-checksum.json").write_text(value)
            with self.subTest(value=value), self.assertRaises(ValueError):
                C.registry_inventory(root, archive, unit["checksum"])

    def test_ancillary_registry_separate_before_after_and_required_unchanged(self):
        _, _, required = self.registry("required")
        extra_root, _, extra = self.registry("ancillary")
        plan = {"units": [required], "consumer": {"package_id": "consumer"},
                "ancillary_catalog": [required, extra], "binding": {"source_seal_sha256": "a" * 64}}
        with patch.object(C, "HOME", self.root):
            first = C.plan_source_observations(plan, {})
            second = C.plan_source_observations(plan, {})
            self.assertEqual(first, second)
            self.assertEqual(set(first[0]), {required["package_id"]})
            self.assertEqual(set(first[1]), {extra["package_id"]})
            self.assertEqual(len(first[3]), 2)
            self.assertIn(str(extra_root / "src/lib.rs"), first[2])
            self.assertEqual(first[1][extra["package_id"]]["targets"], [extra["target"]["src_path"]])
            (extra_root / "src/lib.rs").write_bytes(b"mutation")
            with self.assertRaises(ValueError):
                C.plan_source_observations(plan, {})

    def test_ancillary_local_requires_full_freeze_and_correct_seal(self):
        root = self.root / "workspace"
        root.mkdir()
        manifest, source = root / "Cargo.toml", root / "lib.rs"
        manifest.write_bytes(b"manifest")
        source.write_bytes(b"source")
        unit = {"package_id": "local", "source": None, "workspace_root": str(root),
                "source_seal_sha256": "a" * 64, "manifest_path": str(manifest),
                "target": {"src_path": str(source)}}
        plan = {"units": [], "consumer": {"package_id": "consumer"}, "ancillary_catalog": [unit],
                "binding": {"source_seal_sha256": "a" * 64}}
        frozen = {str(p): IO.sha(p) for p in (manifest, source)}
        with patch.object(C, "REPO", root):
            result = C.plan_source_observations(plan, frozen)
            self.assertEqual(result[0], {})
            self.assertEqual(result[1]["local"]["checksum_file"], None)
            self.assertNotIn("archive", result[1]["local"])
            self.assertEqual(result[2], frozen)
            with self.assertRaises(ValueError):
                C.plan_source_observations(plan, {})
            unit["source_seal_sha256"] = "b" * 64
            with self.assertRaises(ValueError):
                C.plan_source_observations(plan, frozen)

    def test_ps_old_start_new_end_and_reverse_rejected(self):
        now = 10 * 10 ** 9
        IO.process_freshness({"started_ns": now - 2 * 10 ** 9, "finished_ns": now}, now)
        for start, end in ((now - 3 * 10 ** 9, now), (now - 1, now - 2), (now, now + 1),
                           (now - 4 * 10 ** 9, now - 3 * 10 ** 9), (True, now), (-1, now)):
            with self.subTest(start=start, end=end), self.assertRaises(ValueError):
                IO.process_freshness({"started_ns": start, "finished_ns": end}, now)

    def resource(self):
        raw = self.root / "raw"
        raw.write_bytes(b"raw du/df/foreign output")
        sample = self.root / "sample.json"
        IO.exclusive_json(sample, {"stdout": IO.descriptor(raw)})
        observed = {"frame_id": "frame", "run_id": "run", "deadline_ns": 1000, "sample_ns": 1,
                    "watcher_pid": 100, "timeout_pid": 200, "owned_pgid": 200}
        receipt = {**observed, **{key: IO.descriptor(sample) for key in
                                 ("initial_sample", "latest_sample", "foreign_observation")}}
        path = self.root / "resource.json"
        IO.exclusive_json(path, receipt)
        return {**observed, "resource_receipt": IO.descriptor(path)}, receipt

    def session(self, adapter=None):
        return P._GuardSession(adapter, self.root / "frame", {"frame_id": "frame", "run_id": "run"})

    def test_resource_all_receipts_and_raw_retained(self):
        observed, _ = self.resource()
        session = self.session()
        session.retain_resource(observed)
        self.assertEqual(set(session.guard_files), {str(self.root / name) for name in
                                                  ("raw", "sample.json", "resource.json")})

    def test_resource_missing_receipt_rejected(self):
        with self.assertRaises(KeyError):
            self.session().retain_resource({})

    def test_resource_missing_initial_latest_foreign_rejected(self):
        observed, receipt = self.resource()
        for key in ("initial_sample", "latest_sample", "foreign_observation"):
            bad = {k: v for k, v in receipt.items() if k != key}
            path = self.root / (key + ".json")
            IO.exclusive_json(path, bad)
            with self.subTest(key=key), self.assertRaises(KeyError):
                self.session().retain_resource({**observed, "resource_receipt": IO.descriptor(path)})

    def test_resource_missing_raw_rejected(self):
        observed, receipt = self.resource()
        sample = self.root / "empty.json"
        IO.exclusive_json(sample, {})
        path = self.root / "bad-resource.json"
        IO.exclusive_json(path, {**receipt, "initial_sample": IO.descriptor(sample)})
        with self.assertRaises(ValueError):
            self.session().retain_resource({**observed, "resource_receipt": IO.descriptor(path)})

    def test_resource_changed_raw_or_identity_rejected(self):
        observed, _ = self.resource()
        with self.assertRaises(ValueError):
            self.session().retain_resource({**observed, "sample_ns": 2})
        (self.root / "raw").write_bytes(b"changed")
        with self.assertRaises(ValueError):
            self.session().retain_resource(observed)

    def test_resource_immutable_reuse_rejected(self):
        session = self.session()
        session.retain_files({"file": "a" * 64})
        with self.assertRaises(ValueError):
            session.retain_files({"file": "b" * 64})

    def test_nonce_issuance_receipt_required_and_bound(self):
        nonce = "a" * 32
        path = self.root / "nonce.json"
        IO.exclusive_json(path, {"nonce": nonce, "frame_id": "frame", "run_id": "run"})
        class Adapter:
            def child_nonce(self, frame, binding):
                return self.value
        adapter = Adapter()
        adapter.value = {"nonce": nonce, "receipt": IO.descriptor(path)}
        session = self.session(adapter)
        self.assertEqual(session.child_nonce(), nonce)
        self.assertIn(str(path), session.guard_files)
        for bad in (nonce, {"nonce": nonce}, {"nonce": "b" * 32, "receipt": IO.descriptor(path)}):
            adapter.value = bad
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                self.session(adapter).child_nonce()

    def test_guard_policy_real_timeout_names(self):
        self.assertEqual(P.GUARD_POLICY["foreign_observation_timeout_seconds"], 0.5)
        self.assertEqual(P.GUARD_POLICY["du_df_sample_timeout_seconds"], 1)
        self.assertNotIn("foreign_interval_seconds", P.GUARD_POLICY)
        self.assertNotIn("du_df_interval_seconds", P.GUARD_POLICY)

    def test_checksum_present_to_absent_and_absent_to_present_are_distinct(self):
        root, archive, unit = self.registry()
        before = C.checksum_observation(root)
        inventory, _ = C.registry_inventory(root, archive, unit["checksum"])
        path = root / ".cargo-checksum.json"
        path.write_text(json.dumps({"package": unit["checksum"], "files": inventory}))
        present = C.checksum_observation(root)
        self.assertNotEqual(before, present)
        path.rename(self.root / "removed-checksum")
        self.assertNotEqual(present, C.checksum_observation(root))
        self.assertEqual(C.checksum_observation(root), before)

    def test_git_inventory_walk_error_is_rejected(self):
        root = self.root / "git-package"
        root.mkdir()
        error = PermissionError("synthetic git walk denial")
        def failing_walk(*args, **kwargs):
            kwargs["onerror"](error)
            return iter(())
        with patch.object(C.os, "walk", side_effect=failing_walk):
            with self.assertRaisesRegex(PermissionError, "synthetic git walk denial"):
                C.git_inventory(root, {})

    def test_git_ancillary_full_freeze_without_git_execution(self):
        root = self.root / "git-package"
        root.mkdir()
        for name in ("Cargo.toml", "lib.rs", "included.rs"):
            (root / name).write_text(name)
        (root / ".git").mkdir()
        (root / ".git" / "administration").write_bytes(b"not source")
        frozen = {str(p): IO.sha(p) for p in root.iterdir() if p.is_file()}
        unit = {"package_id": "git+https://example.invalid/repo#" + "a" * 40,
                "source": "git+https://example.invalid/repo?rev=abc#" + "a" * 40,
                "source_seal_sha256": "a" * 64, "manifest_path": str(root / "Cargo.toml"),
                "target": {"src_path": str(root / "lib.rs")}}
        plan = {"units": [], "consumer": {"package_id": "consumer"}, "ancillary_catalog": [unit],
                "binding": {"source_seal_sha256": "a" * 64}}
        result = C.plan_source_observations(plan, frozen)
        self.assertEqual(set(result[1]), {unit["package_id"]})
        descriptor = result[1][unit["package_id"]]
        self.assertEqual(set(descriptor["files"]), {"Cargo.toml", "lib.rs", "included.rs"})
        self.assertNotIn("archive", descriptor)
        self.assertEqual(result[3], {})
        self.assertEqual(result[2], frozen)
        self.assertEqual(C.plan_source_observations(plan, frozen), result)
        for change in ("wrong_revision", "wrong_seal", "missing_freeze", "sourcehash", "extra", "missing", "symlink"):
            bad = copy.deepcopy(plan)
            altered = dict(frozen)
            if change == "wrong_revision":
                bad["ancillary_catalog"][0]["source"] = "git+https://example.invalid/repo#short"
            elif change == "wrong_seal":
                bad["ancillary_catalog"][0]["source_seal_sha256"] = "b" * 64
            elif change == "missing_freeze":
                altered.pop(str(root / "included.rs"))
            elif change == "sourcehash":
                altered[str(root / "included.rs")] = "b" * 64
            elif change == "extra":
                (root / "extra").write_bytes(b"extra")
            elif change == "missing":
                (root / "included.rs").rename(self.root / "removed-source")
            else:
                (root / "link").symlink_to(self.root / "removed-source")
            with self.subTest(change=change), self.assertRaises(ValueError):
                C.plan_source_observations(bad, altered)
            if change == "extra":
                (root / "extra").rename(self.root / "removed-extra")
            elif change == "missing":
                (self.root / "removed-source").rename(root / "included.rs")

    def test_catalog_additional_required_target_source_must_be_in_archive(self):
        root, _, unit = self.registry()
        bad = copy.deepcopy(unit)
        bad["target"]["src_path"] = str(self.root / "outside.rs")
        (self.root / "outside.rs").write_bytes(b"outside")
        plan = {"units": [unit], "consumer": {"package_id": "consumer"},
                "ancillary_catalog": [bad], "binding": {"source_seal_sha256": "a" * 64}}
        with patch.object(C, "HOME", self.root), self.assertRaises(ValueError):
            C.plan_source_observations(plan, {})

    def test_archive_traversal_duplicate_and_symlink_rejected(self):
        root, archive, unit = self.registry()
        for kind in ("traversal", "duplicate", "symlink"):
            with tarfile.open(archive, "w:gz") as stream:
                member = tarfile.TarInfo(root.name + ("/../outside" if kind == "traversal" else "/Cargo.toml"))
                member.size = 1
                if kind == "symlink":
                    member.type = tarfile.SYMTYPE
                    member.linkname = "elsewhere"
                stream.addfile(member, io.BytesIO(b"x"))
                if kind == "duplicate":
                    stream.addfile(member, io.BytesIO(b"x"))
            with self.subTest(kind=kind), self.assertRaises(ValueError):
                C.registry_inventory(root, archive, IO.sha(archive))

    def test_resource_nested_process_receipt_reaches_raw_and_missing_rejects(self):
        raw = self.root / "stdout.raw"
        raw.write_bytes(b"raw resource")
        process = self.root / "process.json"
        IO.exclusive_json(process, {"stdout": IO.descriptor(raw)})
        sample = self.root / "sample.json"
        IO.exclusive_json(sample, {"process": IO.descriptor(process)})
        closure = IO.receipt_closure(IO.descriptor(sample), self.root)
        self.assertEqual(set(closure), {str(p) for p in (raw, process, sample)})
        raw.rename(self.root / "missing-raw")
        with self.assertRaises(FileNotFoundError):
            IO.receipt_closure(IO.descriptor(sample), self.root)

    def test_receipt_descriptor_escape_and_missing_sha_rejected(self):
        outside = self.root / "outside"
        outside.write_bytes(b"outside")
        child = self.root / "child"
        child.mkdir()
        with self.assertRaises(ValueError):
            IO.receipt_closure(IO.descriptor(outside), child)
        with self.assertRaises(ValueError):
            IO.receipt_closure({"path": str(outside)}, self.root)

    def test_final_manifest_closure_and_missing_receipt_fail_closed(self):
        observed, _ = self.resource()
        session = self.session()
        session.retain_resource(observed)
        nonce_path = self.root / "nonce.json"
        IO.exclusive_json(nonce_path, {"nonce": "a" * 32, "frame_id": "frame", "run_id": "run"})
        session.nonce_receipt = {"nonce": "a" * 32, "receipt": IO.descriptor(nonce_path)}
        session.retain_files(IO.receipt_closure(session.nonce_receipt["receipt"], self.root))
        session.guard_observations = [{"phase": "synthetic-unit", "observed": observed}]
        session.process_observations = [{"synthetic_unit_not_actual_ps": True}]
        evidence = session.seal_evidence()
        self.assertEqual(evidence["guard_receipt_files"], session.guard_files)
        self.assertEqual(evidence["guard_observations"][0]["observed"], observed)
        for key in (str(nonce_path), str(self.root / "raw")):
            saved = dict(session.guard_files)
            session.guard_files.pop(key)
            with self.subTest(key=key), self.assertRaises(ValueError):
                session.seal_evidence()
            session.guard_files = saved
        session.nonce_receipt = None
        with self.assertRaises(ValueError):
            session.seal_evidence()

    def test_confirmed_verifier_source_interface_registry_local_git(self):
        verifier = importlib.import_module(C.__package__ + ".msrv_join")
        _, _, required = self.registry("required")
        _, _, registry = self.registry("ancillary")
        workspace = self.root / "workspace"
        workspace.mkdir()
        consumer_manifest, consumer_source = workspace / "Cargo.toml", workspace / "main.rs"
        consumer_manifest.write_bytes(b"consumer manifest")
        consumer_source.write_bytes(b"consumer source")
        frozen = {str(p): IO.sha(p) for p in (consumer_manifest, consumer_source)}
        units = []
        for name, source in (("local", None), ("git", "git+https://example.invalid/repo#" + "a" * 40)):
            root = workspace / name if source is None else self.root / name
            root.mkdir()
            for filename in ("Cargo.toml", "lib.rs", "include.rs"):
                path = root / filename
                path.write_bytes(filename.encode())
                frozen[str(path)] = IO.sha(path)
            unit = {"package_id": name, "source": source, "source_seal_sha256": "a" * 64,
                    "manifest_path": str(root / "Cargo.toml"), "target": {"src_path": str(root / "lib.rs")}}
            if source is None:
                unit["workspace_root"] = str(workspace)
            units.append(unit)
        consumer = {"package_id": "consumer", "source": None, "workspace_root": str(workspace),
                    "root_manifest_path": str(consumer_manifest), "manifest_path": str(consumer_manifest),
                    "target": {"src_path": str(consumer_source)}, "source_seal_sha256": "a" * 64}
        plan = {"units": [required], "consumer": consumer,
                "ancillary_catalog": [required, registry, *units, consumer],
                "binding": {"source_seal_sha256": "a" * 64}}
        with patch.object(C, "HOME", self.root), patch.object(C, "REPO", workspace):
            sources, ancillary, observed, checksums = C.plan_source_observations(plan, frozen)
        capture = {"sources": sources, "ancillary_sources": ancillary, "cwd": str(workspace),
                   "files_before": {**frozen, **observed}, "files_after": {**frozen, **observed},
                   "checksum_observations": {p: {"before": s, "after": s} for p, s in checksums.items()}}
        verifier.sources(plan, capture)
        verifier.ancillary_sources(plan, capture)
        verifier.consumer_sources(plan, capture)
        self.assertEqual(set(sources), {required["package_id"]})
        self.assertEqual(set(ancillary), {registry["package_id"], "local", "git"})
        self.assertEqual(len(checksums), 2)
        for missing in (registry["package_id"], "local", "git"):
            bad = copy.deepcopy(capture)
            bad["ancillary_sources"].pop(missing)
            with self.subTest(missing=missing), self.assertRaises(ValueError):
                verifier.ancillary_sources(plan, bad)

    def test_confirmed_verifier_checksum_interface_present_and_phase_negatives(self):
        verifier = importlib.import_module(C.__package__ + ".msrv_join")
        root, archive, unit = self.registry()
        inventory, _ = C.registry_inventory(root, archive, unit["checksum"])
        path = root / ".cargo-checksum.json"
        path.write_text(json.dumps({"package": unit["checksum"], "files": inventory}))
        observed = C.checksum_observation(root)
        files = {str(path): IO.sha(path)}
        capture = {"files_before": files, "files_after": dict(files),
                   "checksum_observations": {str(path): {"before": observed, "after": observed}}}
        verifier.checksum_observation(capture, path, unit["checksum"], inventory)
        for value in ({"after": observed}, {"before": observed},
                      {"before": {"state": "absent"}, "after": observed},
                      {"before": observed, "after": {"state": "absent"}}):
            bad = copy.deepcopy(capture)
            bad["checksum_observations"][str(path)] = value
            with self.subTest(value=value), self.assertRaises(ValueError):
                verifier.checksum_observation(bad, path, unit["checksum"], inventory)


if __name__ == "__main__":
    unittest.main()
