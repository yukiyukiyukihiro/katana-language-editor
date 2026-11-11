"""Identity/edge/feature validation shared by the fixed SDK data versions."""

from pathlib import Path
import re

from . import evidence as E, generation as G, graph


def validate(full_metadata, metadata, before, after, data, root, target=None, facts=None):
    full = graph.validate(full_metadata, after, complete=True)
    packages, nodes = graph.validate(metadata, after, complete=False)
    graph.bind(full, (packages, nodes))
    if target is None or facts is None:
        raise ValueError("selected target/cfg evidence required for SDK proof")
    graph.target_requirements(packages, nodes, target, facts)
    before_groups, after_groups = {}, {}
    for key, record in before.items():
        before_groups.setdefault(key[0], {})[key] = record
    for key, record in after.items():
        after_groups.setdefault(key[0], {})[key] = record
    by_identity = {}
    unknown = []
    for pid, package in packages.items():
        E.package_id(package)
        key = E.identity(package)
        if key in by_identity:
            raise ValueError(f"duplicate metadata package identity: {key}")
        by_identity[key] = pid
        if key not in after:
            raise ValueError(f"metadata identity absent from after-lock: {key}")
        checksum = after[key].get("checksum")
        if package.get("source") == E.REGISTRY and (not isinstance(checksum, str) or not re.fullmatch(r"[0-9a-f]{64}", checksum)):
            raise ValueError(f"invalid after-lock registry checksum: {key}")
        if "checksum" in package and package["checksum"] != checksum:
            raise ValueError(f"metadata/lock checksum mismatch: {key}")
    # 全lock包含はfull graphで検査し、targetには必須SDK閉包を要求する。
    lock_edges = {key: {E.dependency(value, after) for value in item.get("dependencies", [])} for key, item in after.items()}
    for pid, node in nodes.items():
        if pid not in packages:
            raise ValueError(f"resolve node has no package: {pid}")
        declarations = packages[pid].get("dependencies", [])
        for edge in node.get("deps", []):
            if edge["pkg"] not in packages or edge["pkg"] not in nodes:
                raise ValueError(f"dangling metadata normal/dependency edge: {edge['pkg']}")
            key = E.identity(packages[pid])
            target = E.identity(packages[edge["pkg"]])
            if target not in lock_edges[key]:
                raise ValueError(f"metadata dependency edge absent from lock: {key} -> {target}")
            kinds = edge.get("dep_kinds")
            if not isinstance(kinds, list) or not kinds:
                raise ValueError("missing metadata dep_kinds")
            for kind in kinds:
                if kind.get("kind") not in (None, "build", "dev"):
                    raise ValueError("unknown dependency kind")
                matching = [dep for dep in declarations if dep["name"] == target[0] and dep.get("kind") == kind.get("kind")
                            and edge.get("name") == (dep.get("rename") or dep["name"]).replace("-", "_")]
                if not matching:
                    raise ValueError("resolved edge/declaration kind disagreement")
                if target[0] in {**data["sdk"], **data["runtime"]} and not any(E.satisfies(target[1], dep["req"]) for dep in matching):
                    raise ValueError("resolved SDK edge does not satisfy its declaration")
        for declaration in declarations:
            if declaration.get("kind") is None and not declaration.get("optional", False) and declaration.get("target") is None:
                if not any(packages[edge["pkg"]]["name"] == declaration["name"]
                           and any(kind.get("kind") is None for kind in edge["dep_kinds"]) for edge in node.get("deps", [])):
                    raise ValueError("omitted mandatory normal dependency edge")
    roots = [p for p in packages.values() if p["name"] == "katana-parity-check"]
    if len(roots) != 1:
        raise ValueError("expected one private parity root")
    consumer = roots[0]
    if Path(consumer["manifest_path"]).resolve() != (root / "tools/katana-parity-check/Cargo.toml").resolve():
        raise ValueError("metadata root is not the frozen private manifest")
    normal = [dep for dep in consumer["dependencies"] if dep.get("kind") is None]
    manifest = E.tomllib.loads((root / "tools/katana-parity-check/Cargo.toml").read_text())
    if manifest["package"].get("publish") is not False:
        raise ValueError("private SDK requires publish=false")
    if {dep["name"] for dep in normal} != set(manifest["dependencies"]):
        raise ValueError("root metadata/manifest dependency declaration disagreement")
    for name, item in data["sdk"].items():
        found = [dep for dep in normal if dep["name"] == name]
        expected = {"version": "=" + item["version"], "default-features": False, "features": ["sha1"]}
        if (manifest["dependencies"].get(name) != expected or len(found) != 1
                or found[0]["req"] != "=" + item["version"] or found[0].get("uses_default_features") is not False
                or found[0].get("features") != ["sha1"] or found[0].get("optional") is not False):
            raise ValueError(f"exact/minimal root SDK declaration mismatch: {name}")
    pinned = {**data["sdk"], **data["runtime"]}
    for name, item in pinned.items():
        expected = (name, item["version"], E.REGISTRY)
        matches = list(after_groups.get(name, {}))
        if matches != [expected] or after[expected].get("checksum") != item["checksum"]:
            raise ValueError(f"exact SDK lock identity/checksum mismatch: {name}")
        if set(after[expected]) - {"name", "version", "source", "checksum", "dependencies"}:
            raise ValueError(f"unexpected SDK lock record field: {name}")
        previous = list(before_groups.get(name, {}))
        if len(previous) != 1 or previous[0][1] != data["before_sdk"][name]["version"] or previous[0][2] != E.REGISTRY:
            raise ValueError(f"wrong before SDK baseline: {name}")
        if before[previous[0]].get("checksum") != data["before_sdk"][name]["checksum"]:
            raise ValueError(f"wrong before SDK checksum: {name}")
    allowed = set(data["allowed_package_changes"])
    for name in before_groups.keys() | after_groups.keys():
        if name not in allowed:
            left = before_groups.get(name, {})
            right = after_groups.get(name, {})
            if set(left) != set(right):
                raise ValueError(f"protected/non-migration package changed: {name}")
            for key, old_record in left.items():
                new_record = right[key]
                if {k: v for k, v in old_record.items() if k != "dependencies"} != {k: v for k, v in new_record.items() if k != "dependencies"}:
                    raise ValueError(f"protected/non-migration package changed: {name}")
                previous_edges = {E.dependency(value, before) for value in old_record.get("dependencies", [])}
                rewritten = {(dep, pinned[dep]["version"] if dep in allowed else ver, source) for dep, ver, source in previous_edges}
                if rewritten != lock_edges[key]:
                    raise ValueError(f"lock edge changed outside exact SDK migration: {name}")
    seeds = []
    for edge in nodes[consumer["id"]]["deps"]:
        package = packages[edge["pkg"]]
        if package["name"] in data["sdk"] and any(kind.get("kind") is None for kind in edge["dep_kinds"]):
            seeds.append(edge["pkg"])
    if len(seeds) != len(data["sdk"]):
        raise ValueError("missing/duplicate SDK root normal edge")
    visited = set()
    graph.feature_requirements(consumer, nodes[consumer["id"]], packages, nodes, target, facts, set(data["sdk"]))
    todo = list(seeds)
    while todo:
        pid = todo.pop()
        if pid in visited:
            continue
        if pid not in nodes:
            raise ValueError("SDK resolve node missing")
        visited.add(pid)
        package, node = packages[pid], nodes[pid]
        name = package["name"]
        if name in data["deny"]:
            raise ValueError(f"denied normal SDK dependency: {name}")
        if E.msrv(package.get("rust_version")) == "unknown":
            unknown.append(f"{name}@{package['version']}:metadata")
        features = node.get("features")
        if not isinstance(features, list) or len(set(features)) != len(features) or not all(isinstance(feature, str) for feature in features):
            raise ValueError("missing/duplicate resolved feature union")
        if name == data["backend"]["name"]:
            backend = data["backend"]
            if (package["version"] != backend["version"] or package.get("source") != E.REGISTRY
                    or after[E.identity(package)].get("checksum") != backend["checksum"]
                    or set(features) != set(backend["required_features"])):
                raise ValueError("unreviewed resolved zlib-rs backend identity/feature union")
        if name in pinned:
            if set(features) - set(data["allowed_features"][name]):
                raise ValueError(f"unreviewed resolved feature/backend union: {name}")
            if name != "gix-zlib" and "sha1" not in features:
                raise ValueError(f"required SHA-1 feature missing: {name}")
            required = pinned[name]["normal_requirements"]
            normal_edges = [edge for edge in node.get("deps", []) if any(kind.get("kind") is None for kind in edge["dep_kinds"])]
            if sorted(packages[edge["pkg"]]["name"] for edge in normal_edges) != sorted(required):
                raise ValueError(f"published normal SDK dependency closure disagreement: {name}")
            for edge in normal_edges:
                dependency = packages[edge["pkg"]]
                if not E.satisfies(dependency["version"], required[dependency["name"]]):
                    raise ValueError(f"published dependency version requirement mismatch: {name}")
        graph.feature_requirements(package, node, packages, nodes, target, facts)
        for edge in node.get("deps", []):
            if any(kind.get("kind") in (None, "build") and G.active_target(kind.get("target"), target, facts)
                   for kind in edge["dep_kinds"]):
                todo.append(edge["pkg"])
    locked_visited = set()
    lock_todo = [E.identity(packages[pid]) for pid in seeds]
    while lock_todo:
        key = lock_todo.pop()
        if key in locked_visited:
            continue
        locked_visited.add(key)
        if key[0] in data["deny"]:
            raise ValueError(f"denied dependency in SDK lock closure: {key[0]}")
        lock_todo.extend(lock_edges[key])
    for name in pinned:
        if sum(packages[pid]["name"] == name for pid in visited) != 1:
            raise ValueError(f"pinned SDK is not uniquely reachable: {name}")
    return sorted(set(unknown))


