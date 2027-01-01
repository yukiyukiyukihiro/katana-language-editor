"""Finite synthetic evidence tests, not build or live guard success."""

from copy import deepcopy
import json
import os
from pathlib import Path
import unittest

from . import acceptance as A, msrv_files as F
from . import msrv_cleanup as Cleanup
from . import msrv_plan as Plan, contract as K, evidence as E

from .prefixedsupport.normal_entry_fixtures import RESOURCES, module_fixture
from .prefixedsupport.acceptance_files import scratch, create_file
from .prefixedsupport import acceptance_controller as controller


def setUpModule():
    global RUN, ROOT, GUARD, FIXTURE
    FIXTURE = module_fixture(__file__, guard=True)
    RUN, ROOT, GUARD = FIXTURE.run, FIXTURE.root, FIXTURE.guard

class Case(unittest.TestCase):
    def setUp(self):
        self.path = scratch(self, RUN)

    file = create_file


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
        controller.copied_root_fixed_attempt_mapping(self, FIXTURE)

    def test_controller_private_copy_exact_eight(self):
        controller.controller_private_copy_exact_eight(self, FIXTURE)

    def test_copied_root_guard_preserves_source17(self):
        controller.copied_root_guard_preserves_source17(self, FIXTURE)

    def test_frame_copy_mutation_rejected(self):
        controller.frame_copy_mutation_rejected(self, FIXTURE)

    def test_preissued_run_is_once_and_still_generation_bound(self):
        controller.preissued_run_is_once_and_still_generation_bound(self, FIXTURE)

    def test_no_new_group_or_wrapper_or_skip_entry(self):
        controller.no_new_group_or_wrapper_or_skip_entry(self, FIXTURE)

    def test_original_limits_and_all_postflight_preserved(self):
        controller.original_limits_and_all_postflight_preserved(self, FIXTURE)

    def test_ready_precedes_cargo_and_no_additional_timeout_group(self):
        controller.ready_precedes_cargo_and_no_additional_timeout_group(self, FIXTURE)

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
