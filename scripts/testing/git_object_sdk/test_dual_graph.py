"""Dual-graph synthetic saved-input units, not real SDK acceptance."""

import copy
import json
import unittest

from . import audit as A, evidence as E, generation as G, test_audit as old


class DualGraphTests(unittest.TestCase):
    def setUp(self):
        self.fixture = old.FixedSdkAuditTests(methodName="test_fixed_saved_input_control_passes_without_running_sdk")
        self.fixture.setUp()
        self.addCleanup(self.fixture.doCleanups)
        self.frame = self.fixture.frame

    def graph_change(self, role, update):
        path = self.frame / G.OUTPUTS[role]
        value = E.read_json(path)
        update(value)
        path.write_text(json.dumps(value))
        receipt = E.read_json(self.frame / "generation.json")
        receipt["graphs"][role]["metadata_sha256"] = E.sha(path)
        if role == "target":
            receipt["metadata_sha256"] = E.sha(path)
        (self.frame / "generation.json").write_text(json.dumps(receipt))

    def run_audit(self):
        return A.run(self.frame, root=self.fixture.root)

    def reject(self, text):
        result = self.run_audit()
        self.assertFalse(result["ok"], result)
        self.assertTrue(any(text in error for error in result["errors"]), result)

    def record_change(self, update):
        self.fixture.change_json("generation.json", update)

    @staticmethod
    def omit_unused(value):
        package = next(item for item in value["packages"] if item["name"].startswith("unit-only"))
        value["packages"].remove(package)
        value["resolve"]["nodes"] = [item for item in value["resolve"]["nodes"] if item["id"] != package["id"]]

    def test_dg_target_can_omit_unselected_lock_identity_only_with_complete_full_graph(self):
        self.graph_change("target", self.omit_unused)
        self.assertTrue(self.run_audit()["ok"])

    def test_dg_full_missing_lock_identity_is_not_subset_acceptance(self):
        self.graph_change("full", self.omit_unused)
        self.reject("coverage")

    def test_dg_target_missing_sdk_identity_rejected_with_complete_full(self):
        def remove(value):
            value["packages"] = [item for item in value["packages"] if item["name"] != "gix-hash"]
            value["resolve"]["nodes"] = [item for item in value["resolve"]["nodes"] if "#gix-hash@" not in item["id"]]
        self.graph_change("target", remove)
        self.reject("dangling")

    def test_dg_target_additional_identity_rejected_even_after_hash_reseal(self):
        def add(value):
            package = copy.deepcopy(value["packages"][0])
            package.update(name="rogue", version="1.0.0", id=E.REGISTRY + "#rogue@1.0.0")
            value["packages"].append(package)
        self.graph_change("target", add)
        self.reject("absent from after-lock")

    def test_dg_full_missing_resolve_node_rejected(self):
        self.graph_change("full", lambda value: value["resolve"]["nodes"].pop())
        self.reject("node coverage")

    def test_dg_full_only_node_feature_shape_not_hidden_by_target_filter(self):
        omitted = next(item for item in self.fixture.metadata["packages"] if item["name"].startswith("unit-only"))["id"]
        self.graph_change("target", self.omit_unused)
        self.graph_change("full", lambda value: next(n for n in value["resolve"]["nodes"] if n["id"] == omitted).pop("features"))
        self.reject("resolved feature union")

    def test_dg_target_missing_resolve_node_rejected(self):
        self.graph_change("target", lambda value: value["resolve"]["nodes"].pop())
        self.reject("node coverage")

    def test_dg_target_missing_mandatory_sdk_edge_not_excused_by_full(self):
        pid = self.fixture.package("gix-object")["id"]
        self.graph_change("target", lambda value: next(n for n in value["resolve"]["nodes"] if n["id"] == pid)["deps"].pop())
        self.reject("omitted mandatory")

    def test_dg_full_missing_edge_not_excused_by_target(self):
        pid = self.fixture.package("gix-object")["id"]
        self.graph_change("full", lambda value: next(n for n in value["resolve"]["nodes"] if n["id"] == pid)["deps"].pop())
        self.reject("omitted mandatory")

    def test_dg_full_non_sdk_lock_edge_cannot_be_hidden(self):
        first, second = [p for p in self.fixture.metadata["packages"] if p["name"].startswith("unit-only")][:2]
        for records in (self.fixture.before, self.fixture.after):
            next(item for item in records if item["name"] == first["name"])["dependencies"] = [second["name"] + " 1.0.0"]
        self.fixture.seal()
        self.reject("full graph lock edge coverage")

    def test_dg_target_sdk_feature_union_cannot_be_hidden_in_full(self):
        pid = self.fixture.package("gix-hash")["id"]
        self.graph_change("full", lambda value: next(n for n in value["resolve"]["nodes"] if n["id"] == pid)["features"].append("sha256"))
        self.graph_change("target", lambda value: next(n for n in value["resolve"]["nodes"] if n["id"] == pid)["features"].append("sha256"))
        self.reject("feature/backend")

    def test_dg_full_all_features_does_not_replace_target_feature_policy(self):
        pid = self.fixture.package("gix-hash")["id"]
        self.graph_change("full", lambda value: next(n for n in value["resolve"]["nodes"] if n["id"] == pid)["features"].append("sha256"))
        self.assertTrue(self.run_audit()["ok"])

    def test_dg_target_feature_absent_from_full_is_rejected(self):
        pid = self.fixture.package("gix-hash")["id"]
        self.graph_change("target", lambda value: next(n for n in value["resolve"]["nodes"] if n["id"] == pid)["features"].append("default"))
        self.reject("feature union disagreement")

    def test_dg_unknown_target_msrv_remains_pending(self):
        pid = self.fixture.package("gix-hash")["id"]
        def unknown(value):
            next(p for p in value["packages"] if p["id"] == pid)["rust_version"] = None
        self.graph_change("full", unknown)
        self.graph_change("target", unknown)
        result = self.run_audit()
        self.assertFalse(result["ok"])
        self.assertEqual(result["status"], "pending")
        self.assertTrue(result["unknown_msrv"])

    def test_dg_target_package_source_declarations_must_match_full(self):
        self.graph_change("target", lambda value: value["packages"][-1].update(rust_version="1.94"))
        self.reject("identity/declaration")

    def test_dg_duplicate_target_edge_rejected(self):
        pid = self.fixture.package("gix-object")["id"]
        def duplicate(value):
            deps = next(n for n in value["resolve"]["nodes"] if n["id"] == pid)["deps"]
            deps.append(copy.deepcopy(deps[0]))
        self.graph_change("target", duplicate)
        self.reject("duplicate resolved")

    def test_dg_missing_full_saved_metadata_fails_closed(self):
        (self.frame / "metadata-full.json").unlink()
        with self.assertRaisesRegex(ValueError, "missing regular input"):
            self.run_audit()

    def test_dg_missing_target_saved_metadata_fails_closed(self):
        (self.frame / "metadata.json").unlink()
        with self.assertRaisesRegex(ValueError, "missing regular input"):
            self.run_audit()

    def test_dg_missing_full_receipt_record_rejected(self):
        self.record_change(lambda value: value["graphs"].pop("full"))
        self.reject("both full and target")

    def test_dg_full_command_cannot_be_target_filtered(self):
        self.record_change(lambda value: value["graphs"]["full"].update(command=G.commands(value["target"])["target"]))
        self.reject("full metadata generation receipt")

    def test_dg_full_requires_all_features_and_no_invented_all_targets_option(self):
        self.assertEqual(G.commands("x")["full"], ["cargo", "metadata", "--locked", "--format-version", "1", "--all-features"])
        self.record_change(lambda value: value["graphs"]["full"]["command"].append("--all-targets"))
        self.reject("full metadata generation receipt")

    def test_dg_target_command_cannot_be_full_command(self):
        self.record_change(lambda value: value["graphs"]["target"].update(command=G.commands(value["target"])["full"]))
        self.reject("target metadata generation receipt")

    def test_dg_full_nonzero_exit_rejected(self):
        self.record_change(lambda value: value["graphs"]["full"].update(exit_code=101))
        self.reject("full metadata generation receipt")

    def test_dg_target_boolean_exit_not_zero(self):
        self.record_change(lambda value: value["graphs"]["target"].update(exit_code=False))
        self.reject("target metadata generation receipt")

    def test_dg_full_hash_mismatch_rejected(self):
        self.record_change(lambda value: value["graphs"]["full"].update(metadata_sha256="0" * 64))
        self.reject("full metadata generation receipt")

    def test_dg_extra_generation_field_rejected_not_ignored(self):
        self.record_change(lambda value: value.update(skip_full=True))
        self.reject("field set disagreement")

    def test_dg_full_freeze_hash_mismatch_rejected(self):
        self.record_change(lambda value: value["graphs"]["full"].update(freeze_sha256="0" * 64))
        self.reject("full metadata generation receipt")

    def test_dg_target_selection_hash_mismatch_rejected(self):
        self.record_change(lambda value: value["graphs"]["target"].update(selection_sha256="0" * 64))
        self.reject("target metadata generation receipt")

    def test_dg_success_schema_requires_both_roles_and_matches_runtime_field_set(self):
        schema = E.read_json(A.ROOT / "scripts/testing/git_object_sdk/contracts/generation-v2.schema.json")
        self.assertEqual(schema["properties"]["graphs"]["required"], ["full", "target"])
        self.assertEqual(schema["properties"]["graphs"]["properties"]["full"]["properties"]["command"]["const"],
                         G.commands(self.fixture.data["targets"][0])["full"])
        receipt = E.read_json(self.frame / "generation.json")
        expected = set(schema["$defs"]["binding"]["required"]) | set(schema["required"])
        self.assertEqual(set(receipt), expected)
        for role in ("full", "target"):
            expected_record = set(schema["$defs"]["binding"]["required"]) | set(schema["$defs"]["record"]["required"])
            self.assertEqual(set(receipt["graphs"][role]), expected_record)

    def test_dg_target_hash_mismatch_rejected(self):
        self.record_change(lambda value: value["graphs"]["target"].update(metadata_sha256="0" * 64))
        self.reject("target metadata generation receipt")

    def test_dg_different_run_receipts_cannot_be_joined(self):
        self.record_change(lambda value: value["graphs"]["full"].update(run_id="b" * 32))
        self.reject("full metadata generation receipt")

    def test_dg_different_frame_receipts_cannot_be_joined(self):
        self.record_change(lambda value: value["graphs"]["target"].update(frame_id="other"))
        self.reject("target metadata generation receipt")

    def test_dg_full_source17_hash_mismatch_rejected(self):
        self.record_change(lambda value: value["graphs"]["full"].update(source17_sha256="0" * 64))
        self.reject("full metadata generation receipt")

    def test_dg_full_after_lock_hash_mismatch_rejected(self):
        self.record_change(lambda value: value["graphs"]["full"].update(after_sha256="0" * 64))
        self.reject("full metadata generation receipt")

    def test_dg_frozen_controller_replacement_rejected(self):
        (self.frame / "controller/frame_guard.py").write_text("changed fixture controller")
        self.reject("controller freeze changed")

    def test_dg_parent_selected_target_must_equal_both_receipts(self):
        self.fixture.change_json("sdk-pin-selection.json", lambda value: value.update(target=self.fixture.data["targets"][1]))
        self.reject("parent target")

    def test_dg_full_workspace_root_mismatch_rejected(self):
        self.graph_change("full", lambda value: value.update(workspace_root="/unrelated/root"))
        self.reject("workspace root")

    def test_dg_three_os_targets_remain_fixed(self):
        self.assertEqual(set(self.fixture.data["targets"]), {"aarch64-apple-darwin", "x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu"})

    def test_dg_each_supported_target_has_a_bound_saved_input_fixture(self):
        for index, target in enumerate(self.fixture.data["targets"]):
            self.fixture.seal()
            receipt = E.read_json(self.frame / "generation.json")
            selection = E.read_json(self.frame / "sdk-pin-selection.json")
            selection["target"] = target
            (self.frame / "sdk-pin-selection.json").write_text(json.dumps(selection))
            receipt.update(target=target, command=G.commands(target)["target"], selection_sha256=E.sha(self.frame / "sdk-pin-selection.json"))
            for role in G.OUTPUTS:
                receipt["graphs"][role].update(target=target, command=G.commands(target)[role], selection_sha256=receipt["selection_sha256"])
            self.fixture.reseal_cfg_target(receipt)
            (self.frame / "generation.json").write_text(json.dumps(receipt))
            with self.subTest(target=target):
                self.assertTrue(A.run(self.frame, report=f"target-{index}.json", root=self.fixture.root)["ok"])
