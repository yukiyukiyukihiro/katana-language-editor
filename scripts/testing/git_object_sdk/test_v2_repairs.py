"""Pure saved-data regressions for the two P1s and file-entity P2."""

import copy
import json
import os
from pathlib import Path
import unittest

from . import evidence as E, generation as G, graph, test_dual_graph as dual

BASE = Path(__file__).resolve().parent / "test_resources"
MAC = "aarch64-apple-darwin"
WINDOWS = "x86_64-pc-windows-msvc"
MAC_TEXT = 'target_arch="aarch64"\ntarget_os="macos"\ntarget_env=""\ntarget_vendor="apple"\ntarget_endian="little"\ntarget_pointer_width="64"\ntarget_family="unix"\nunix\n'


class CfgTests(unittest.TestCase):
    def setUp(self):
        self.facts = G.cfg_facts(MAC_TEXT)

    def test_v2_cfg_nested_and_trailing_comma(self):
        self.assertTrue(G.active_target('cfg(all(unix, any(target_os = "macos", windows,), not(windows),))', MAC, self.facts))

    def test_v2_cfg_exact_triple_not_substring(self):
        self.assertTrue(G.active_target(MAC, MAC, self.facts))
        self.assertFalse(G.active_target(WINDOWS, MAC, self.facts))
        self.assertFalse(G.active_target(MAC + "-suffix", MAC, self.facts))

    def test_v2_cfg_known_false_and_empty_operators(self):
        self.assertFalse(G.active_target('cfg(any(windows, target_os="linux"))', MAC, self.facts))
        self.assertTrue(G.active_target("cfg(all())", MAC, self.facts))
        self.assertFalse(G.active_target("cfg(any())", MAC, self.facts))

    def test_v2_cfg_facts_not_inferred_from_triple(self):
        self.assertTrue(G.active_target("cfg(unix)", WINDOWS, self.facts))

    def test_v2_cfg_unknown_does_not_short_circuit_to_success(self):
        # 一次設計によりcustom atom拒否だけを設定/未設定の完全一致へ移行する。
        for configured in (False, True):
            facts = G.cfg_facts(MAC_TEXT + ('mystery\nfeature="std"\ndebug_assertions\ntarget_oss="macos"\n' if configured else ""))
            expected = {'cfg(any(unix, mystery))': True, 'cfg(all(windows, mystery))': False,
                        'cfg(not(mystery))': not configured, 'cfg(feature="std")': configured,
                        'cfg(debug_assertions)': configured, 'cfg(target_oss="macos")': configured}
            for expression, value in expected.items():
                with self.subTest(configured=configured, expression=expression):
                    self.assertEqual(G.active_target(expression, MAC, facts), value)
            for expression in ('cfg(any(unix, mystery()))', 'cfg(all(windows, mystery()))'):
                with self.assertRaisesRegex(ValueError, "unknown cfg operator"):
                    G.active_target(expression, MAC, facts)

    def test_v2_cfg_malformed_and_code_not_evaluated(self):
        for expression in ('cfg(unix)junk', 'cfg(not())', 'cfg(not(unix, windows))', 'cfg(unix windows)',
                           "cfg(target_os='macos')", 'cfg(__import__("os"))', 'cfg(unix or windows)',
                           'cfg(all(unix,,windows))', 'unix', 'cfg(cfg(unix))', 'cfg(unix # hi\n)'):
            with self.subTest(expression=expression), self.assertRaises(ValueError):
                G.active_target(expression, MAC, self.facts)

    def test_v2_cfg_missing_or_duplicate_facts_rejected(self):
        for text in ("unix\n", MAC_TEXT + "unix\n", MAC_TEXT + "all(unix)\n"):
            with self.subTest(text=text), self.assertRaises(ValueError):
                G.cfg_facts(text)


class RepairAuditTests(unittest.TestCase):
    def setUp(self):
        dual.DualGraphTests.setUp(self)

    graph_change = dual.DualGraphTests.graph_change
    run_audit = dual.DualGraphTests.run_audit
    reject = dual.DualGraphTests.reject
    record_change = dual.DualGraphTests.record_change

    def conditional(self, kind=None, expression="cfg(unix)"):
        package = self.fixture.package("gix-object")
        declaration = package["dependencies"][0]
        edge = self.fixture.node("gix-object")["deps"][0]
        declaration.update(kind=kind, target=expression)
        edge["dep_kinds"] = [{"kind": kind, "target": expression}]
        self.fixture.seal()
        return package["id"], edge["pkg"]

    def remove_target_edge(self, pid, destination):
        def remove(value):
            node = next(n for n in value["resolve"]["nodes"] if n["id"] == pid)
            node["deps"] = [edge for edge in node["deps"] if edge["pkg"] != destination]
        self.graph_change("target", remove)

    def test_v2_target_cfgunix_missing_normal_rejected_with_full_intact(self):
        self.remove_target_edge(*self.conditional())
        self.reject("omitted mandatory target normal/build")

    def test_v2_target_cfgunix_missing_build_rejected_with_full_intact(self):
        self.remove_target_edge(*self.conditional(kind="build"))
        self.reject("omitted mandatory target normal/build")

    def test_v2_target_exact_selected_triple_missing_build_rejected(self):
        self.remove_target_edge(*self.conditional(kind="build", expression=MAC))
        self.reject("omitted mandatory target normal/build")

    def test_v2_target_missing_dep_kind_cannot_hide_conditional_requirement(self):
        pid, destination = self.conditional()
        def remove_kind(value):
            edge = next(n for n in value["resolve"]["nodes"] if n["id"] == pid)["deps"][0]
            edge["dep_kinds"] = [{"kind": "dev", "target": "cfg(unix)"}]
        self.graph_change("target", remove_kind)
        self.reject("kind disagreement")

    def test_v2_unknown_cfg_rejected_even_if_edge_present(self):
        # custom名は有効なatom。未知operatorの拒否は両方のfact集合で維持する。
        for configured in (False, True):
            self.conditional(expression="cfg(any(unix, unknown_condition))")
            if configured:
                path = self.frame / G.CFG_OUTPUT
                path.write_text(path.read_text() + "unknown_condition\n")
                receipt = E.read_json(self.frame / "generation.json")
                for record in [receipt, receipt["cfg"], *receipt["graphs"].values()]:
                    record["cfg_sha256"] = E.sha(path)
                (self.frame / "generation.json").write_text(json.dumps(receipt))
            from . import audit as A
            self.assertTrue(A.run(self.frame, report=f"custom-{configured}.json", root=self.fixture.root)["ok"])
            facts = G.cfg_facts((self.frame / G.CFG_OUTPUT).read_text())
            self.assertEqual(G.active_target("cfg(unknown_condition)", MAC, facts), configured)
            self.conditional(expression="cfg(any(unix, unknown_condition()))")
            result = A.run(self.frame, report=f"operator-{configured}.json", root=self.fixture.root)
            self.assertFalse(result["ok"])
            self.assertIn("unknown cfg operator", " ".join(result["errors"]))

    def test_v2_full_conditional_kind_coverage_not_just_target_identity(self):
        pid, destination = self.conditional()
        def remove(value):
            next(n for n in value["resolve"]["nodes"] if n["id"] == pid)["deps"].pop(0)
        self.graph_change("full", remove)
        self.reject("omitted mandatory")

    def feature_case(self, mode="declared"):
        parent = self.fixture.package("gix-hash")
        dep = parent["dependencies"][0]
        child = self.fixture.package(dep["name"])
        if mode == "declared":
            dep["features"] = ["std"]
        elif mode == "default":
            dep["uses_default_features"] = True
            child["features"]["default"] = ["std"]
            self.fixture.node(child["name"])["features"].append("default")
        elif mode in ("strong", "weak", "local"):
            alias = dep.get("rename") or dep["name"]
            parent["features"]["sha1"] = ["other"] if mode == "local" else [alias + ("?/std" if mode == "weak" else "/std")]
            if mode == "local":
                parent["features"]["other"] = []
                self.fixture.node("gix-hash")["features"].append("other")
        child["features"]["std"] = []
        self.fixture.node(child["name"])["features"].append("std")
        self.fixture.seal()
        return parent, child

    def test_v2_declaration_feature_missing_only_in_target_not_hidden_by_full(self):
        _, child = self.feature_case()
        self.graph_change("target", lambda value: next(n for n in value["resolve"]["nodes"] if n["id"] == child["id"])["features"].remove("std"))
        self.reject("required declaration/default/forwarded feature")

    def test_v2_declaration_feature_removed_from_both_unions_still_rejected(self):
        _, child = self.feature_case()
        self.fixture.node(child["name"])["features"].remove("std")
        self.fixture.seal()
        self.reject("required declaration/default/forwarded feature")

    def test_v2_default_feature_propagation_is_required(self):
        _, child = self.feature_case("default")
        self.fixture.node(child["name"])["features"].remove("default")
        self.fixture.seal()
        self.reject("required declaration/default/forwarded feature")

    def test_v2_default_local_feature_expansion_is_required(self):
        _, child = self.feature_case("default")
        self.fixture.node(child["name"])["features"].remove("std")
        self.fixture.seal()
        self.reject("required local feature missing")

    def test_v2_default_without_default_definition_is_noop(self):
        _, child = self.feature_case()
        self.fixture.package("gix-hash")["dependencies"][0]["uses_default_features"] = True
        self.fixture.seal()
        self.assertTrue(self.run_audit()["ok"])

    def test_v2_dependency_feature_forwarding_strong_required(self):
        _, child = self.feature_case("strong")
        self.fixture.node(child["name"])["features"].remove("std")
        self.fixture.seal()
        self.reject("required declaration/default/forwarded feature")

    def test_v2_dependency_feature_forwarding_weak_required_when_active(self):
        _, child = self.feature_case("weak")
        self.fixture.node(child["name"])["features"].remove("std")
        self.fixture.seal()
        self.reject("required declaration/default/forwarded feature")

    def test_v2_local_feature_expansion_required(self):
        parent, _ = self.feature_case("local")
        self.fixture.node(parent["name"])["features"].remove("other")
        self.fixture.seal()
        self.reject("required local feature missing")

    def test_v2_default_and_declaration_positive_control(self):
        self.feature_case("default")
        self.assertTrue(self.run_audit()["ok"])

    def test_v2_sdk_build_dependency_feature_propagation_required(self):
        _, parent = self.feature_case()
        child = next(p for p in self.fixture.metadata["packages"] if p["name"].startswith("unit-only"))
        child["features"]["std"] = []
        parent["dependencies"].append({"name": child["name"], "req": "^1.0.0", "kind": "build", "optional": False,
                                       "target": "cfg(unix)", "features": ["std"], "uses_default_features": False})
        self.fixture.node(parent["name"])["deps"].append({"name": child["name"].replace("-", "_"), "pkg": child["id"],
                                                         "dep_kinds": [{"kind": "build", "target": "cfg(unix)"}]})
        for records in (self.fixture.before, self.fixture.after):
            next(p for p in records if p["name"] == parent["name"]).setdefault("dependencies", []).append(child["name"] + " 1.0.0")
        self.fixture.seal()
        self.reject("required declaration/default/forwarded feature")

    def test_v2_hardlinked_full_target_rejected_even_with_valid_hashes(self):
        path = self.frame / "metadata-full.json"
        path.unlink()
        os.link(self.frame / "metadata.json", path)
        self.reject("distinct file entities")

    def test_v2_equal_bytes_distinct_entities_are_valid(self):
        full, target = self.frame / "metadata-full.json", self.frame / "metadata.json"
        self.assertEqual(E.sha(full), E.sha(target))
        self.assertFalse(full.samefile(target))
        self.assertTrue(self.run_audit()["ok"])

    def test_v2_cfg_receipt_binding_matrix(self):
        original = E.read_json(self.frame / "generation.json")
        changes = {"run_id": "b" * 32, "frame_id": "other", "target": WINDOWS,
                   "command": G.cfg_command(WINDOWS), "exit_code": False, "cfg_sha256": "0" * 64,
                   "source17_sha256": "0" * 64, "after_sha256": "0" * 64, "context_sha256": "0" * 64}
        for index, (key, value) in enumerate(changes.items()):
            receipt = copy.deepcopy(original)
            receipt["cfg"][key] = value
            (self.frame / "generation.json").write_text(json.dumps(receipt))
            with self.subTest(key=key):
                from . import audit as A
                result = A.run(self.frame, report=f"cfg-{index}.json", root=self.fixture.root)
                self.assertFalse(result["ok"], result)
                self.assertIn("rustc cfg receipt", " ".join(result["errors"]))

    def test_v2_cfg_output_change_rejected(self):
        with (self.frame / G.CFG_OUTPUT).open("a") as stream:
            stream.write('target_feature="injected"\n')
        self.reject("bound to locked inputs")

    def test_v2_cargo_rustflags_context_refused_even_after_hash_reseal(self):
        (self.frame / G.CONTEXT_OUTPUT).write_text(json.dumps({"environment": {"RUSTFLAGS": "--cfg windows"}, "cargo_config_files": {}}))
        receipt = E.read_json(self.frame / "generation.json")
        checksum = E.sha(self.frame / G.CONTEXT_OUTPUT)
        for record in [receipt, receipt["cfg"], *receipt["graphs"].values()]:
            record["context_sha256"] = checksum
        (self.frame / "generation.json").write_text(json.dumps(receipt))
        self.reject("cfg equivalence unproven")

    def test_v2_cargo_config_context_refused(self):
        with self.assertRaisesRegex(ValueError, "cfg equivalence unproven"):
            G.require_context({"environment": {}, "cargo_config_files": {"/fixture/.cargo/config.toml": "0" * 64}})


class SavedRealDeclarationTests(unittest.TestCase):
    def setUp(self):
        self.metadata = E.read_json(BASE / "actual-frame/metadata.json")
        self.packages = E.unique(self.metadata["packages"], "id")
        self.nodes = E.unique(self.metadata["resolve"]["nodes"], "id")
        self.facts = G.cfg_facts(MAC_TEXT)

    def package(self, name):
        return next(p for p in self.packages.values() if p["name"] == name)

    def test_v2_real_memmap2_cfgunix_libc_missing_rejected(self):
        package = self.package("memmap2")
        declaration = next(d for d in package["dependencies"] if d["name"] == "libc" and d["target"] == "cfg(unix)")
        self.assertFalse(declaration["optional"])
        node = self.nodes[package["id"]]
        self.assertTrue(graph.declaration_edges(declaration, node, self.packages))
        selected = {pid: p for pid, p in self.packages.items() if p["name"] in ("memmap2", "libc")}
        graph.target_requirements(selected, self.nodes, MAC, self.facts)
        node["deps"] = [e for e in node["deps"] if self.packages[e["pkg"]]["name"] != "libc"]
        with self.assertRaisesRegex(ValueError, "omitted mandatory target normal/build"):
            graph.target_requirements(selected, self.nodes, MAC, self.facts)

    def test_v2_real_memmap2_inactive_windows_can_omit_unix_libc(self):
        package = self.package("memmap2")
        declaration = next(d for d in package["dependencies"] if d["name"] == "libc" and d["target"] == "cfg(unix)")
        self.assertFalse(G.active_target(declaration["target"], WINDOWS, G.cfg_facts(MAC_TEXT.replace('target_family="unix"\nunix', 'target_family="windows"\nwindows'))))
        self.nodes[package["id"]]["deps"] = []
        selected = {pid: p for pid, p in self.packages.items() if p["name"] in ("memmap2", "libc")}
        windows_facts = G.cfg_facts(MAC_TEXT.replace('target_family="unix"\nunix', 'target_family="windows"\nwindows'))
        graph.target_requirements(selected, self.nodes, WINDOWS, windows_facts)

    def test_v2_real_same_destination_keeps_unselected_dep_kinds(self):
        package = self.package("arboard")
        edge = next(e for e in self.nodes[package["id"]]["deps"] if e["name"] == "image")
        self.assertGreater(len(edge["dep_kinds"]), 1)
        values = [G.active_target(k["target"], MAC, self.facts) for k in edge["dep_kinds"]]
        self.assertIn(True, values)
        self.assertIn(False, values)
        for kind in edge["dep_kinds"]:
            declaration = next(d for d in package["dependencies"] if d["name"] == "image" and d["target"] == kind["target"])
            self.assertTrue(graph.declaration_edges(declaration, self.nodes[package["id"]], self.packages))

    def test_v2_real_unknown_custom_cfg_is_explicitly_unproven(self):
        # 保存実宣言のcustom atom拒否だけを移行し、実graph全体の合格にはしない。
        declarations = [d for p in self.packages.values() for d in p["dependencies"]
                        if d.get("target") == "cfg(crossbeam_loom)"]
        self.assertEqual(len(declarations), 2)
        for configured in (False, True):
            facts = G.cfg_facts(MAC_TEXT + ("crossbeam_loom\n" if configured else ""))
            for declaration in declarations:
                self.assertEqual(G.active_target(declaration["target"], MAC, facts), configured)
            with self.assertRaisesRegex(ValueError, "omitted mandatory target normal/build"):
                graph.target_requirements(self.packages, self.nodes, MAC, facts)

    def test_v2_real_gix_hash_sha1dc_std_missing_rejected(self):
        package, child = self.package("gix-hash"), self.package("sha1dc")
        declaration = next(d for d in package["dependencies"] if d["name"] == "sha1dc")
        self.assertIn("std", declaration["features"])
        graph.feature_requirements(package, self.nodes[package["id"]], self.packages, self.nodes, MAC, self.facts)
        self.nodes[child["id"]]["features"].remove("std")
        with self.assertRaisesRegex(ValueError, "required declaration/default/forwarded feature"):
            graph.feature_requirements(package, self.nodes[package["id"]], self.packages, self.nodes, MAC, self.facts)

    def test_v2_saved_unknown_msrv_eleven_remains_pending(self):
        names = {"gix-object", "gix-hash", "gix-odb", "gix-pack"}
        todo = [p["id"] for p in self.packages.values() if p["name"] in names]
        visited, unknown = set(), []
        while todo:
            pid = todo.pop()
            if pid in visited:
                continue
            visited.add(pid)
            package = self.packages[pid]
            if E.msrv(package.get("rust_version")) == "unknown":
                unknown.append(package["name"])
            todo.extend(e["pkg"] for e in self.nodes[pid]["deps"] if any(k["kind"] in (None, "build") for k in e["dep_kinds"]))
        self.assertEqual(len(unknown), 11)
        self.assertFalse((BASE / "actual-frame/metadata-full.json").exists())
