"""保存済みmetadataの依存宣言・ターゲット・MSRVの検査。"""

from .. import evidence as E, generation as G, graph
from .audit_cases_v2_repairs import BASE, MAC, WINDOWS, MAC_TEXT, windows_facts


def saved_set_up(test):
    test.metadata = E.read_json(BASE / "actual-frame/metadata.json")
    test.packages = E.unique(test.metadata["packages"], "id")
    test.nodes = E.unique(test.metadata["resolve"]["nodes"], "id")
    test.facts = G.cfg_facts(MAC_TEXT)


def find_package(test, name):
    return next(p for p in test.packages.values() if p["name"] == name)


def real_memmap2_missing(test):
    package = find_package(test, "memmap2")
    declaration = next(d for d in package["dependencies"] if d["name"] == "libc" and d["target"] == "cfg(unix)")
    node = test.nodes[package["id"]]
    selected = {pid: p for pid, p in test.packages.items() if p["name"] in ("memmap2", "libc")}
    test.assertFalse(declaration["optional"])
    test.assertTrue(graph.declaration_edges(declaration, node, test.packages))
    graph.target_requirements(selected, test.nodes, MAC, test.facts)
    node["deps"] = [e for e in node["deps"] if test.packages[e["pkg"]]["name"] != "libc"]
    return selected


def real_memmap2_windows(test):
    package = find_package(test, "memmap2")
    declaration = next(d for d in package["dependencies"] if d["name"] == "libc" and d["target"] == "cfg(unix)")
    test.assertFalse(G.active_target(declaration["target"], WINDOWS, windows_facts()))
    test.nodes[package["id"]]["deps"] = []
    selected = {pid: p for pid, p in test.packages.items() if p["name"] in ("memmap2", "libc")}
    return selected


def real_same_destination(test):
    package_value = find_package(test, "arboard")
    edge = next(e for e in test.nodes[package_value["id"]]["deps"] if e["name"] == "image")
    test.assertGreater(len(edge["dep_kinds"]), 1)
    values = [G.active_target(k["target"], MAC, test.facts) for k in edge["dep_kinds"]]
    test.assertIn(True, values)
    test.assertIn(False, values)
    for kind in edge["dep_kinds"]:
        declaration = next(d for d in package_value["dependencies"]
                           if d["name"] == "image" and d["target"] == kind["target"])
        test.assertTrue(graph.declaration_edges(declaration, test.nodes[package_value["id"]], test.packages))


def real_unknown_cfg(test):
    declarations = [d for p in test.packages.values() for d in p["dependencies"]
                    if d.get("target") == "cfg(crossbeam_loom)"]
    test.assertEqual(len(declarations), 2)
    for configured in (False, True):
        facts = G.cfg_facts(MAC_TEXT + ("crossbeam_loom\n" if configured else ""))
        for declaration in declarations:
            test.assertEqual(G.active_target(declaration["target"], MAC, facts), configured)
        with test.assertRaisesRegex(ValueError, "omitted mandatory target normal/build"):
            graph.target_requirements(test.packages, test.nodes, MAC, facts)


def real_feature_missing(test):
    package_value, child = find_package(test, "gix-hash"), find_package(test, "sha1dc")
    declaration = next(d for d in package_value["dependencies"] if d["name"] == "sha1dc")
    test.assertIn("std", declaration["features"])
    graph.feature_requirements(package_value, test.nodes[package_value["id"]], test.packages,
                               test.nodes, MAC, test.facts)
    test.nodes[child["id"]]["features"].remove("std")


def saved_unknown_msrv(test):
    names = {"gix-object", "gix-hash", "gix-odb", "gix-pack"}
    todo = [p["id"] for p in test.packages.values() if p["name"] in names]
    visited, unknown = set(), []
    while todo:
        pid = todo.pop()
        if pid in visited:
            continue
        visited.add(pid)
        package_value = test.packages[pid]
        if E.msrv(package_value.get("rust_version")) == "unknown":
            unknown.append(package_value["name"])
        todo.extend(e["pkg"] for e in test.nodes[pid]["deps"]
                    if any(k["kind"] in (None, "build") for k in e["dep_kinds"]))
    test.assertEqual(len(unknown), 11)


def reject_real_feature_missing(test):
    real_feature_missing(test)
    with test.assertRaisesRegex(ValueError, "required declaration/default/forwarded feature"):
        graph.feature_requirements(find_package(test, "gix-hash"), test.nodes[find_package(test, "gix-hash")["id"]],
                                   test.packages, test.nodes, MAC, test.facts)
