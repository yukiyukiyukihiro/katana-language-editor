"""Input construction for cfg, dependency, feature, and real-frame cases."""

import json
from pathlib import Path

from .. import audit as A, evidence as E, generation as G, graph
from . import audit_cases_dual_graph as dual

BASE = Path(__file__).resolve().parents[1] / "test_resources"
MAC = "aarch64-apple-darwin"
WINDOWS = "x86_64-pc-windows-msvc"
MAC_TEXT = 'target_arch="aarch64"\ntarget_os="macos"\ntarget_env=""\ntarget_vendor="apple"\ntarget_endian="little"\ntarget_pointer_width="64"\ntarget_family="unix"\nunix\n'


def unknown_facts(configured):
    suffix = 'mystery\nfeature="std"\ndebug_assertions\ntarget_oss="macos"\n' if configured else ""
    return G.cfg_facts(MAC_TEXT + suffix)


def unknown_expected(configured):
    return {
        'cfg(any(unix, mystery))': True,
        'cfg(all(windows, mystery))': False,
        'cfg(not(mystery))': not configured,
        'cfg(feature="std")': configured,
        'cfg(debug_assertions)': configured,
        'cfg(target_oss="macos")': configured,
    }


def conditional(test, kind=None, expression="cfg(unix)"):
    package = test.fixture.package("gix-object")
    declaration = package["dependencies"][0]
    edge = test.fixture.node("gix-object")["deps"][0]
    declaration.update(kind=kind, target=expression)
    edge["dep_kinds"] = [{"kind": kind, "target": expression}]
    test.fixture.seal()
    return package["id"], edge["pkg"]


def remove_target_edge(test, pid, destination):
    def remove(value):
        node = next(n for n in value["resolve"]["nodes"] if n["id"] == pid)
        node["deps"] = [edge for edge in node["deps"] if edge["pkg"] != destination]
    test.graph_change("target", remove)


def feature_case(test, mode="declared"):
    parent = test.fixture.package("gix-hash")
    dep = parent["dependencies"][0]
    child = test.fixture.package(dep["name"])
    if mode == "declared":
        dep["features"] = ["std"]
    elif mode == "default":
        dep["uses_default_features"] = True
        child["features"]["default"] = ["std"]
        test.fixture.node(child["name"])["features"].append("default")
    elif mode in ("strong", "weak", "local"):
        alias = dep.get("rename") or dep["name"]
        parent["features"]["sha1"] = ["other"] if mode == "local" else [alias + ("?/std" if mode == "weak" else "/std")]
        if mode == "local":
            parent["features"]["other"] = []
            test.fixture.node("gix-hash")["features"].append("other")
    child["features"]["std"] = []
    test.fixture.node(child["name"])["features"].append("std")
    test.fixture.seal()
    return parent, child


def cfg_receipt_changes():
    return {
        "run_id": "b" * 32, "frame_id": "other", "target": WINDOWS,
        "command": G.cfg_command(WINDOWS), "exit_code": False,
        "cfg_sha256": "0" * 64, "source17_sha256": "0" * 64,
        "after_sha256": "0" * 64, "context_sha256": "0" * 64,
    }


def build_dependency_feature(test, parent):
    child = next(p for p in test.fixture.metadata["packages"] if p["name"].startswith("unit-only"))
    child["features"]["std"] = []
    parent["dependencies"].append({"name": child["name"], "req": "^1.0.0", "kind": "build", "optional": False,
                                    "target": "cfg(unix)", "features": ["std"], "uses_default_features": False})
    test.fixture.node(parent["name"])["deps"].append({"name": child["name"].replace("-", "_"), "pkg": child["id"],
                                                        "dep_kinds": [{"kind": "build", "target": "cfg(unix)"}]})
    for records in (test.fixture.before, test.fixture.after):
        next(p for p in records if p["name"] == parent["name"]).setdefault("dependencies", []).append(child["name"] + " 1.0.0")
    test.fixture.seal()
    return child


def windows_facts():
    return G.cfg_facts(MAC_TEXT.replace('target_family="unix"\nunix', 'target_family="windows"\nwindows'))


def remove_kind(test):
    pid, _ = conditional(test)
    def update(value):
        edge = next(n for n in value["resolve"]["nodes"] if n["id"] == pid)["deps"][0]
        edge["dep_kinds"] = [{"kind": "dev", "target": "cfg(unix)"}]
    test.graph_change("target", update)


def unknown_cfg_repair(test):
    for configured in (False, True):
        conditional(test, expression="cfg(any(unix, unknown_condition))")
        if configured:
            path = test.frame / G.CFG_OUTPUT
            path.write_text(path.read_text() + "unknown_condition\n")
            receipt = E.read_json(test.frame / "generation.json")
            for record in [receipt, receipt["cfg"], *receipt["graphs"].values()]:
                record["cfg_sha256"] = E.sha(path)
            (test.frame / "generation.json").write_text(json.dumps(receipt))
        test.assertTrue(A.run(test.frame, report=f"custom-{configured}.json", root=test.fixture.root)["ok"])
        facts = G.cfg_facts((test.frame / G.CFG_OUTPUT).read_text())
        test.assertEqual(G.active_target("cfg(unknown_condition)", MAC, facts), configured)
        conditional(test, expression="cfg(any(unix, unknown_condition()))")
        result = A.run(test.frame, report=f"operator-{configured}.json", root=test.fixture.root)
        test.assertFalse(result["ok"])
        test.assertIn("unknown cfg operator", " ".join(result["errors"]))


def remove_full_conditional(test):
    pid, _ = conditional(test)
    test.graph_change("full", lambda value: next(n for n in value["resolve"]["nodes"] if n["id"] == pid)["deps"].pop(0))


def remove_target_feature(test, mode="declared", feature="std"):
    _, child = feature_case(test, mode)
    test.graph_change("target", lambda value: next(n for n in value["resolve"]["nodes"] if n["id"] == child["id"])["features"].remove(feature))


def remove_saved_feature(test, mode="declared", feature="std"):
    _, child = feature_case(test, mode)
    test.fixture.node(child["name"])["features"].remove(feature)
    test.fixture.seal()


def remove_local_feature(test):
    parent, _ = feature_case(test, "local")
    test.fixture.node(parent["name"])["features"].remove("other")
    test.fixture.seal()


def no_default_definition(test):
    feature_case(test)
    test.fixture.package("gix-hash")["dependencies"][0]["uses_default_features"] = True
    test.fixture.seal()


def reject_resealed_flags(self):
    (self.frame / G.CONTEXT_OUTPUT).write_text(json.dumps({"environment": {"RUSTFLAGS": "--cfg windows"}, "cargo_config_files": {}}))
    receipt = E.read_json(self.frame / "generation.json")
    checksum = E.sha(self.frame / G.CONTEXT_OUTPUT)
    for record in [receipt, receipt["cfg"], *receipt["graphs"].values()]:
        record["context_sha256"] = checksum
    (self.frame / "generation.json").write_text(json.dumps(receipt))
    self.reject("cfg equivalence unproven")
