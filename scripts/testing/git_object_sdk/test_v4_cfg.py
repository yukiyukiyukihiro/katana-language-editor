"""限定pure fixture。Cargo本体/runtime/MSRV/実metadata取得の受入ではない。"""
import copy
import json
from pathlib import Path
import tempfile
import unittest

from . import evidence as E, generation as G, graph, test_v2_repairs as v2, test_v3_repairs as v3

BASE = Path(__file__).resolve().parent / "test_resources"
TARGETS = (v2.MAC, v2.WINDOWS, "x86_64-unknown-linux-gnu")


class AtomTests(unittest.TestCase):
    def test_v4_exact_custom_atoms_and_keyvalues_both_directions_three_triples(self):
        expressions = {"cfg(crossbeam_loom)": True, "cfg(crossbeam)": False,
                       'cfg(custom_mode="checked")': True, 'cfg(custom_mode="check")': False,
                       "cfg(custom_mode)": False, 'cfg(crossbeam_loom="")': False,
                       "cfg(not(crossbeam_loom))": False,
                       'cfg(all(crossbeam_loom, custom_mode="checked"))': True,
                       'cfg(any(crossbeam_loom, custom_mode="checked"))': True}
        for target in TARGETS:
            for configured in (False, True):
                facts = G.cfg_facts(v2.MAC_TEXT + ('crossbeam_loom\ncustom_mode="checked"\n' if configured else ""))
                for expression, present in expressions.items():
                    expected = present if configured else expression == "cfg(not(crossbeam_loom))"
                    with self.subTest(target=target, configured=configured, expression=expression):
                        self.assertEqual(G.active_target(expression, target, facts), expected)

    def test_v4_custom_value_exact_case_and_multiple_values(self):
        facts = G.cfg_facts(v2.MAC_TEXT + 'custom="one"\ncustom="two"\ncustom=""\n')
        for value, expected in (("one", True), ("two", True), ("", True), ("One", False), ("three", False)):
            self.assertEqual(G.active_target('cfg(custom=' + json.dumps(value) + ')', v2.MAC, facts), expected)

    def test_v4_unknown_operators_and_invalid_names_rejected_without_short_circuit(self):
        facts = G.cfg_facts(v2.MAC_TEXT)
        for expression in ('cfg(any(unix, mystery(unix)))', 'cfg(all(windows, mystery()))',
                           'cfg(not(mystery()))', 'cfg(bad-name)', 'cfg(0name)', 'cfg(é)', 'cfg(_)',
                           'cfg(custom.name)', 'cfg(custom::name)', 'cfg(cfg(unix))'):
            with self.subTest(expression=expression), self.assertRaises(ValueError):
                G.active_target(expression, v2.MAC, facts)

    def test_v4_invalid_fact_names_and_duplicate_custom_facts_rejected(self):
        for suffix in ('_\n', 'bad-name\n', '0name\n', 'é\n', 'custom\ncustom\n', 'custom="x"\ncustom="x"\n'):
            with self.subTest(suffix=suffix), self.assertRaises(ValueError):
                G.cfg_facts(v2.MAC_TEXT + suffix)

    def test_v4_saved_target467_conditions_are_parseable_pure_data_only(self):
        saved = E.read_json(BASE / "actual-frame/metadata.json")
        self.assertEqual(len(saved["packages"]), 467)
        self.assertEqual(len(saved["resolve"]["nodes"]), 467)
        conditions = {d["target"] for p in saved["packages"] for d in p["dependencies"] if d.get("target")}
        conditions.update(k["target"] for n in saved["resolve"]["nodes"] for d in n["deps"]
                          for k in d["dep_kinds"] if k.get("target"))
        self.assertIn("cfg(crossbeam_loom)", conditions)
        observations = []
        for target in TARGETS:
            for configured in (False, True):
                text = v2.MAC_TEXT
                if target == v2.WINDOWS:
                    text = text.replace('target_arch="aarch64"', 'target_arch="x86_64"').replace('target_os="macos"', 'target_os="windows"').replace('target_env=""', 'target_env="msvc"').replace('target_vendor="apple"', 'target_vendor="pc"').replace('target_family="unix"\nunix', 'target_family="windows"\nwindows')
                elif target == TARGETS[2]:
                    text = text.replace('target_arch="aarch64"', 'target_arch="x86_64"').replace('target_os="macos"', 'target_os="linux"').replace('target_env=""', 'target_env="gnu"').replace('target_vendor="apple"', 'target_vendor="unknown"')
                facts = G.cfg_facts(text + ("crossbeam_loom\n" if configured else ""))
                results = {c: G.active_target(c, target, facts) for c in sorted(conditions)}
                self.assertEqual(results["cfg(crossbeam_loom)"], configured)
                self.assertEqual(G.active_target("cfg(not(crossbeam_loom))", target, facts), not configured)
                def reference(tree):
                    if tree[0] == "atom":
                        return tree[1:] in facts
                    operands = [reference(arg) for arg in tree[1]]
                    return {"cfg": lambda: operands[0], "not": lambda: not operands[0],
                            "all": lambda: False not in operands, "any": lambda: True in operands}[tree[0]]()
                for condition, value in results.items():
                    expected = reference(G.parse_cfg(condition)) if condition.startswith("cfg(") else condition == target
                    self.assertEqual(value, expected, condition)
                self.assertTrue(all(type(v) is bool for v in results.values()))
                observations.append({"target": target, "crossbeam_loom": configured,
                                     "synthetic_facts": sorted([list(f) for f in facts], key=repr), "results": results})
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary) / "saved-target-condition-result.json"
            output.write_text(json.dumps({
                "scope": "saved target467 condition evaluator only; synthetic facts, not real metadata acceptance",
                "condition_count": len(conditions), "observations": observations}, indent=2) + "\n")
            self.assertEqual(E.read_json(output), {
                "scope": "saved target467 condition evaluator only; synthetic facts, not real metadata acceptance",
                "condition_count": len(conditions), "observations": observations})


class BoundAtomTests(unittest.TestCase):
    setUp = v3.V3RepairTests.setUp
    graph_change = v3.V3RepairTests.graph_change
    reject = v3.V3RepairTests.reject
    run_audit = v3.V3RepairTests.run_audit
    select_target = v3.V3RepairTests.select_target
    reseal_context = v3.V3RepairTests.reseal_context
    feature_case = v3.V3RepairTests.feature_case

    def configure(self, suffix):
        path = self.frame / G.CFG_OUTPUT
        path.write_text(path.read_text() + suffix)
        receipt = E.read_json(self.frame / "generation.json")
        for record in [receipt, receipt["cfg"], *receipt["graphs"].values()]:
            record["cfg_sha256"] = E.sha(path)
        (self.frame / "generation.json").write_text(json.dumps(receipt))

    def test_v4_custom_conditions_keep_target_feature_obligations_three_triples(self):
        for target in TARGETS:
            for expression, suffix in (("cfg(crossbeam_loom)", "crossbeam_loom\n"),
                                       ("cfg(not(crossbeam_loom))", ""),
                                       ('cfg(all(crossbeam_loom, custom="x"))', 'crossbeam_loom\ncustom="x"\n'),
                                       ('cfg(any(crossbeam_loom, custom="x"))', 'custom="x"\n')):
                self.fixture.metadata = copy.deepcopy(self.base_metadata)
                parent, child = self.feature_case()
                parent["dependencies"][0]["target"] = expression
                edge = next(e for e in self.fixture.node(parent["name"])["deps"] if e["pkg"] == child["id"])
                edge["dep_kinds"][0]["target"] = expression
                self.fixture.seal()
                self.select_target(target)
                self.configure(suffix)
                with self.subTest(target=target, expression=expression):
                    self.assertTrue(self.run_audit()["ok"])
                    self.graph_change("target", lambda m: next(n for n in m["resolve"]["nodes"] if n["id"] == child["id"])["features"].remove("std"))
                    self.reject("required declaration/default/forwarded feature")

    def test_v4_custom_fact_cannot_bypass_unbound_context(self):
        self.configure("crossbeam_loom\n")
        context = E.read_json(self.frame / G.CONTEXT_OUTPUT)
        context["binding"]["frame"] = str(self.frame / "other")
        self.reseal_context(context)
        self.reject("source/run/frame binding disagreement")

    def test_v4_inactive_custom_does_not_weaken_fixed_sdk_closure(self):
        for target in TARGETS:
            for expression, suffix in (("cfg(crossbeam_loom)", ""),
                                       ("cfg(not(crossbeam_loom))", "crossbeam_loom\n")):
                self.fixture.metadata = copy.deepcopy(self.base_metadata)
                parent, child = self.feature_case()
                parent["dependencies"][0]["target"] = expression
                edge = next(e for e in self.fixture.node(parent["name"])["deps"] if e["pkg"] == child["id"])
                edge["dep_kinds"][0]["target"] = expression
                self.fixture.seal()
                self.select_target(target)
                self.configure(suffix)
                def remove(metadata):
                    node = next(n for n in metadata["resolve"]["nodes"] if n["id"] == parent["id"])
                    node["deps"] = [e for e in node["deps"] if e["pkg"] != child["id"]]
                self.graph_change("target", remove)
                with self.subTest(target=target, expression=expression):
                    metadata = E.read_json(self.frame / "metadata.json")
                    facts = G.cfg_facts((self.frame / G.CFG_OUTPUT).read_text())
                    self.assertFalse(G.active_target(expression, target, facts))
                    graph.target_requirements(E.unique(metadata["packages"], "id"),
                                              E.unique(metadata["resolve"]["nodes"], "id"), target, facts)
                    # 条件評価の非活性は、より強い固定SDK閉包契約の免除にはしない。
                    self.reject("published normal SDK dependency closure disagreement")

    def test_v4_custom_fact_cannot_bypass_unknown_flags_or_config(self):
        self.configure("crossbeam_loom\n")
        original = E.read_json(self.frame / G.CONTEXT_OUTPUT)
        for key in ("environment", "cargo_config_files"):
            context = copy.deepcopy(original)
            context[key] = {"RUSTFLAGS" if key == "environment" else "/unproven/config": "--cfg crossbeam_loom"}
            self.reseal_context(context)
            with self.subTest(key=key):
                self.reject("cfg equivalence unproven")
