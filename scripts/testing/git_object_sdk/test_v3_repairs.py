"""P1 regressions using actual Python validators and disk-backed pure units."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest

from . import audit as A, evidence as E, generation as G, test_dual_graph as dual, test_v2_repairs as v2


class V3RepairTests(unittest.TestCase):
    graph_change = dual.DualGraphTests.graph_change
    reject = dual.DualGraphTests.reject
    feature_case = v2.RepairAuditTests.feature_case

    def setUp(self):
        dual.DualGraphTests.setUp(self)
        self.base_metadata = copy.deepcopy(self.fixture.metadata)

    def run_audit(self):
        count = len(list(self.frame.glob("v3-audit-*.json")))
        return A.run(self.frame, report=f"v3-audit-{count}.json", root=self.fixture.root)

    def select_target(self, target):
        receipt = E.read_json(self.frame / "generation.json")
        selection = E.read_json(self.frame / "sdk-pin-selection.json")
        selection["target"] = target
        (self.frame / "sdk-pin-selection.json").write_text(json.dumps(selection))
        receipt.update(target=target, command=G.commands(target)["target"],
                       selection_sha256=E.sha(self.frame / "sdk-pin-selection.json"))
        for role in G.OUTPUTS:
            receipt["graphs"][role].update(target=target, command=G.commands(target)[role],
                                          selection_sha256=receipt["selection_sha256"])
        self.fixture.reseal_cfg_target(receipt)
        (self.frame / "generation.json").write_text(json.dumps(receipt))

    def literal_case(self, target, missing=True, kind=None):
        self.fixture.metadata = copy.deepcopy(self.base_metadata)
        parent, child = self.feature_case()
        declaration = parent["dependencies"][0]
        declaration.update(target=target, kind=kind)
        edge = next(e for e in self.fixture.node(parent["name"])["deps"] if e["pkg"] == child["id"])
        edge["dep_kinds"] = [{"kind": kind, "target": target}]
        self.fixture.seal()
        self.select_target(target)
        result = self.run_audit()
        self.assertTrue(result["ok"], result)
        if missing:
            self.graph_change("target", lambda m: next(n for n in m["resolve"]["nodes"] if n["id"] == child["id"])["features"].remove("std"))
            self.reject("required declaration/default/forwarded feature")

    def test_v3_mac_literal_std_missing_rejected(self):
        self.literal_case("aarch64-apple-darwin")

    def test_v3_windows_literal_std_missing_rejected(self):
        self.literal_case("x86_64-pc-windows-msvc")

    def test_v3_linux_literal_std_missing_rejected(self):
        self.literal_case("x86_64-unknown-linux-gnu")

    def test_v3_literal_positive_controls_all_three(self):
        for target in self.fixture.data["targets"]:
            with self.subTest(target=target):
                self.literal_case(target, missing=False)

    def reseal_context(self, context):
        (self.frame / G.CONTEXT_OUTPUT).write_text(json.dumps(context))
        receipt = E.read_json(self.frame / "generation.json")
        for record in [receipt, receipt["cfg"], *receipt["graphs"].values()]:
            record["context_sha256"] = E.sha(self.frame / G.CONTEXT_OUTPUT)
        (self.frame / "generation.json").write_text(json.dumps(receipt))

    def test_v3_controller_operational_environment_accepted_and_sealed(self):
        context = E.read_json(self.frame / G.CONTEXT_OUTPUT)
        self.assertFalse(context["environment"])
        self.assertEqual(context["operational"], G.operational_environment(self.fixture.root, self.frame))
        G.require_context(context, G.context_binding(E.read_json(self.frame / "generation.json"), self.frame))
        self.assertTrue(self.run_audit()["ok"])

    def test_v3_every_operational_value_tamper_rejected_after_hash_reseal(self):
        context = E.read_json(self.frame / G.CONTEXT_OUTPUT)
        for key in context["operational"]:
            changed = copy.deepcopy(context)
            changed["operational"][key] += "-injected"
            self.reseal_context(changed)
            with self.subTest(key=key):
                self.reject("fixed controller expectations")

    def test_v3_operational_missing_extra_and_wrong_type_rejected(self):
        context = E.read_json(self.frame / G.CONTEXT_OUTPUT)
        for mode in ("missing", "extra", "type"):
            changed = copy.deepcopy(context)
            if mode == "missing":
                changed["operational"].pop("CARGO_BUILD_JOBS")
            elif mode == "extra":
                changed["operational"]["CARGO_FUTURE_FLAG"] = "true"
            else:
                changed["operational"]["CARGO_BUILD_JOBS"] = 1
            self.reseal_context(changed)
            with self.subTest(mode=mode):
                self.reject("fixed controller expectations")

    def test_v3_binding_each_field_tamper_rejected_after_hash_reseal(self):
        context = E.read_json(self.frame / G.CONTEXT_OUTPUT)
        for key in context["binding"]:
            changed = copy.deepcopy(context)
            changed["binding"][key] = False if key == "locked" else "injected"
            self.reseal_context(changed)
            with self.subTest(key=key):
                self.reject("source/run/frame binding disagreement")

    def test_v3_operational_relabelled_as_semantic_is_not_ignored(self):
        context = E.read_json(self.frame / G.CONTEXT_OUTPUT)
        context["environment"]["CARGO_BUILD_JOBS"] = context["operational"].pop("CARGO_BUILD_JOBS")
        self.reseal_context(context)
        self.reject("cfg equivalence unproven")

    def test_v3_context_unknown_structure_rejected(self):
        context = E.read_json(self.frame / G.CONTEXT_OUTPUT)
        context["ignored_flags"] = "--cfg evil"
        self.reseal_context(context)
        self.reject("structured operational context/binding")

    def test_v3_context_hash_must_match_each_cfg_and_graph_record(self):
        original = E.read_json(self.frame / "generation.json")
        for role in ("cfg", "full", "target"):
            receipt = copy.deepcopy(original)
            record = receipt["cfg"] if role == "cfg" else receipt["graphs"][role]
            record["context_sha256"] = "0" * 64
            (self.frame / "generation.json").write_text(json.dumps(receipt))
            with self.subTest(role=role):
                self.reject("receipt")

    def test_v3_unknown_env_flags_and_config_fail_closed(self):
        context = E.read_json(self.frame / G.CONTEXT_OUTPUT)
        for key in ("CARGO_UNKNOWN_FLAG", "CARGO_ENCODED_RUSTFLAGS", "RUSTFLAGS", "RUSTC_WRAPPER",
                    "RUSTUP_UNKNOWN", "RUSTDOCFLAGS", "RUSTC_WORKSPACE_WRAPPER", "KLE_UNKNOWN", "KATANA_UNKNOWN", "RAYON_UNKNOWN"):
            environ = {**context["operational"], key: "injected"}
            observed = G.bind_context(G.cargo_context(self.fixture.root, environ), context["binding"])
            self.assertIn(key, observed["environment"])
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, "cfg equivalence unproven"):
                G.require_context(observed)

    def test_v3_customcfg_stays_rejected_on_each_triple(self):
        # 旧IDを保持し、一次設計に従いcustom atomだけを両方向へ移行する。
        for target in self.fixture.data["targets"]:
            for configured in (False, True):
                facts = G.cfg_facts(v2.MAC_TEXT + ("crossbeam_loom\n" if configured else ""))
                with self.subTest(target=target, configured=configured):
                    self.assertEqual(G.active_target("cfg(crossbeam_loom)", target, facts), configured)
                    self.assertEqual(G.active_target("cfg(not(crossbeam_loom))", target, facts), not configured)
                    self.assertTrue(G.active_target("cfg(any(unix, crossbeam_loom))", target, facts))
                    with self.assertRaisesRegex(ValueError, "unknown cfg operator"):
                        G.active_target("cfg(any(unix, crossbeam_loom()))", target, facts)

    def test_v3_empty_legacy_context_cannot_claim_operational_proof(self):
        self.reseal_context({"environment": {}, "cargo_config_files": {}})
        self.reject("structured operational context/binding")

    def test_v3_original_v2_accepts_literal_std_omission_all_three(self):
        base = Path(__file__).resolve().parent / "test_resources"
        source = base / "v2-negative-control/audit_core.py"
        spec = importlib.util.spec_from_file_location("scripts.testing.git_object_sdk.v2_original_core", source)
        original = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(original)
        for target in self.fixture.data["targets"]:
            self.literal_case(target)
            with self.subTest(target=target):
                self.assertEqual(original.validate(E.read_json(self.frame / "metadata-full.json"),
                    E.read_json(self.frame / "metadata.json"), E.lock_packages(self.frame / "before.toml"),
                    E.lock_packages(self.frame / "after.toml"), self.fixture.data, self.fixture.root,
                    target, G.cfg_facts((self.frame / G.CFG_OUTPUT).read_text())), [])

    def test_v3_original_v2_rejects_controller_fixed_environment(self):
        base = Path(__file__).resolve().parent / "test_resources"
        source = base / "v2-negative-control/generation.py"
        spec = importlib.util.spec_from_file_location("v2_original_generation", source)
        original = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(original)
        context = {"environment": G.operational_environment(self.fixture.root, self.frame), "cargo_config_files": {}}
        with self.assertRaisesRegex(ValueError, "cfg equivalence unproven"):
            original.require_context(context)

    def test_v3_target467_full724_contract_unchanged(self):
        self.assertEqual(len(self.fixture.metadata["packages"]), 724)
        path = Path(__file__).resolve().parent / "test_resources/actual-frame/metadata.json"
        saved = E.read_json(path)
        self.assertEqual(len(saved["packages"]), 467)
        self.assertEqual(len(saved["resolve"]["nodes"]), 467)
