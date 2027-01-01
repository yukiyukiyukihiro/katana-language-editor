"""Derive required SDK units from validated saved graphs, never check output."""

from copy import deepcopy
from pathlib import Path
import re

from . import evidence as E, generation as G, graph

NATIVE = "aarch64-apple-darwin"
BINDING = ("frame_id", "run_id", "freeze_sha256", "generation_sha256",
           "selection_sha256", "contract_sha256", "source_seal_sha256",
           "lock_sha256", "controller_sha256", "output_seal_sha256")
LIBRARIES = {"lib", "rlib", "dylib", "staticlib", "cdylib", "proc-macro"}


def binding(value):
    if not isinstance(value, dict) or set(value) != set(BINDING):
        raise ValueError("missing/extraneous MSRV binding fields")
    for field, item in value.items():
        if not isinstance(item, str) or not item:
            raise ValueError("empty MSRV binding")
        if field.endswith("sha256") and not re.fullmatch(r"[0-9a-f]{64}", item):
            raise ValueError("invalid MSRV binding hash")
    return deepcopy(value)


def native_cfg(facts):
    needed = {("target_arch", "aarch64"), ("target_os", "macos"),
              ("target_vendor", "apple"), ("target_env", ""), ("target_family", "unix"),
              ("target_endian", "little"), ("target_pointer_width", "64")}
    if any({item for item in facts if item[0] == field} != {(field, value)} for field, value in needed):
        raise ValueError("not fixed native macOS cfg")


def key(unit):
    return G.canonical_sha(unit)


def ancillary_catalog(packages, nodes, members, root, lock, target, facts, expected_binding):
    catalog, visited = {}, set()
    work = [(pid, "target") for pid in members]
    while work:
        pid, context = work.pop()
        package, node = packages[pid], nodes[pid]
        if any("proc-macro" in t["kind"] for t in package["targets"]):
            context = "host"
        if (pid, context) in visited:
            continue
        visited.add((pid, context))
        graph.feature_requirements(package, node, packages, nodes, target, facts)
        features = sorted(node["features"])
        for crate in package["targets"]:
            kinds = set(crate["kind"])
            if not set(crate.get("required-features", [])).issubset(features):
                continue
            custom = kinds == {"custom-build"}
            library = bool(kinds & LIBRARIES)
            if not custom and not library and pid not in members:
                continue
            if not custom and not library and not kinds.issubset({"bin", "test", "example", "bench"}):
                continue
            modes = [False] if custom or "proc-macro" in kinds else ([False, True] if crate.get("test", True) else [False])
            if pid not in members:
                modes = [False]
            if kinds in ({"test"}, {"bench"}):
                modes = [True]
            for test in modes:
                unit = {"package_id": pid, "name": package["name"], "version": package["version"],
                        "source": package["source"], "metadata_rust_version": package.get("rust_version"),
                        "manifest_path": package["manifest_path"], "target": deepcopy(crate),
                        "features": features, "context": "host" if custom else context, "test": test}
                if package["source"] == E.REGISTRY:
                    unit["checksum"] = lock[E.identity(package)]["checksum"]
                elif package["source"] is None:
                    unit.update(workspace_root=root, source_seal_sha256=expected_binding["source_seal_sha256"])
                elif isinstance(package["source"], str) and package["source"].startswith("git+"):
                    if lock[E.identity(package)]["source"] != package["source"]:
                        raise ValueError("ancillary git lock source mismatch")
                    unit["source_seal_sha256"] = expected_binding["source_seal_sha256"]
                else:
                    raise ValueError("unsupported ancillary source")
                catalog[key(unit)] = unit
        for edge in node["deps"]:
            for kind in edge["dep_kinds"]:
                edge_kind = kind.get("kind")
                if edge_kind == "dev" and pid not in members:
                    continue
                if edge_kind not in (None, "build", "dev"):
                    raise ValueError("unsupported ancillary dependency kind")
                if G.active_target(kind.get("target"), target, facts):
                    work.append((edge["pkg"], "host" if edge_kind == "build" else context))
    return [catalog[k] for k in sorted(catalog)]


def validate_catalog(plan, expected_binding):
    catalog = plan.get("ancillary_catalog")
    if not isinstance(catalog, list) or not all(isinstance(u, dict) for u in catalog):
        raise ValueError("missing ancillary catalog")
    logical = set()
    identities = {u["package_id"]: tuple(u.get(f) for f in
                  ("name", "version", "source", "checksum", "manifest_path", "metadata_rust_version"))
                  for u in plan.get("units", []) if isinstance(u, dict)}
    for u in catalog:
        if type(u.get("test")) is not bool or u.get("context") not in ("host", "target"):
            raise ValueError("invalid ancillary test/context")
        source = u.get("source")
        git_source = isinstance(source, str) and source.startswith("git+")
        if source not in (None, E.REGISTRY) and not git_source:
            raise ValueError("invalid ancillary source")
        E.package_id({"id": u["package_id"], "name": u["name"], "version": u["version"],
                      "source": source, "manifest_path": u["manifest_path"]})
        target, features = u["target"], u["features"]
        if (not isinstance(target, dict) or not isinstance(features, list)
                or not all(isinstance(f, str) for f in features) or features != sorted(set(features))):
            raise ValueError("invalid ancillary features/target")
        for field in ("kind", "crate_types"):
            values = target.get(field)
            if not isinstance(values, list) or not values or not all(isinstance(v, str) for v in values) or len(set(values)) != len(values):
                raise ValueError("invalid ancillary target kind/type")
        if (not isinstance(target.get("name"), str) or not target["name"].replace("-", "_").isidentifier()
                or not isinstance(target.get("src_path"), str) or not Path(target["src_path"]).is_absolute()
                or not isinstance(u["manifest_path"], str) or not Path(u["manifest_path"]).is_absolute()):
            raise ValueError("invalid ancillary target/source path")
        kinds = set(target["kind"])
        if not kinds.issubset(LIBRARIES | {"custom-build", "bin", "test", "example", "bench"}):
            raise ValueError("unsupported ancillary target kind")
        if "custom-build" in kinds:
            if (target["kind"] != ["custom-build"] or target["name"] != "build-script-build"
                    or target["crate_types"] != ["bin"] or u["context"] != "host" or u["test"]):
                raise ValueError("invalid ancillary custom-build")
        if "proc-macro" in kinds and (u["context"] != "host" or u["test"]):
            raise ValueError("invalid ancillary proc-macro")
        required = target.get("required-features", [])
        if not isinstance(required, list) or not all(isinstance(f, str) for f in required) or not set(required).issubset(features):
            raise ValueError("ancillary target features unavailable")
        if source == E.REGISTRY:
            if not isinstance(u.get("checksum"), str) or not re.fullmatch(r"[0-9a-f]{64}", u["checksum"]):
                raise ValueError("invalid ancillary lock checksum")
        elif git_source:
            if (not re.fullmatch(r"git\+[^#]+#[0-9a-f]{40}", source)
                    or u.get("source_seal_sha256") != expected_binding["source_seal_sha256"] or "checksum" in u):
                raise ValueError("ancillary git source freeze mismatch")
        elif (u.get("workspace_root") != plan["consumer"]["workspace_root"]
                or u.get("source_seal_sha256") != expected_binding["source_seal_sha256"]
                or not Path(u["manifest_path"]).is_relative_to(u["workspace_root"])
                or not Path(target["src_path"]).is_relative_to(u["workspace_root"])):
            raise ValueError("ancillary local source freeze mismatch")
        identity = tuple(u.get(f) for f in ("name", "version", "source", "checksum", "manifest_path", "metadata_rust_version"))
        if identities.setdefault(u["package_id"], identity) != identity:
            raise ValueError("inconsistent ancillary package identity")
        logical_key = (u["package_id"], G.canonical_sha(target), tuple(features), u["context"], u["test"])
        if logical_key in logical:
            raise ValueError("duplicate ancillary unit")
        logical.add(logical_key)
    return catalog
