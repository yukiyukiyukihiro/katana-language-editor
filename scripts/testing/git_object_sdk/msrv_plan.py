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


def consumer_record(full, metadata, package, node, expected_binding):
    members = metadata.get("workspace_members")
    if (not isinstance(members, list) or not all(isinstance(v, str) for v in members)
            or len(members) != len(set(members)) or package["id"] not in members
            or full.get("workspace_members") != members
            or full.get("workspace_root") != metadata.get("workspace_root")):
        raise ValueError("private consumer not selected as exact workspace member")
    bins = [t for t in package["targets"] if t["kind"] == ["bin"]]
    if len(bins) != 1:
        raise ValueError("private consumer normal bin target not unique")
    record = {"package_id": package["id"], "name": package["name"], "version": package["version"],
              "source": package.get("source"), "metadata_rust_version": package.get("rust_version"),
              "manifest_path": package["manifest_path"], "target": deepcopy(bins[0]),
              "features": sorted(node["features"]), "context": "target",
              "workspace_root": metadata["workspace_root"], "workspace_members": deepcopy(members),
              "root_manifest_path": str(Path(metadata["workspace_root"]) / "Cargo.toml"),
              "source_seal_sha256": expected_binding["source_seal_sha256"]}
    return validate_consumer(record, expected_binding)


def validate_consumer(c, expected_binding):
    if not isinstance(c, dict) or c.get("name") != "katana-parity-check" or c.get("source") is not None:
        raise ValueError("missing/external private consumer")
    E.package_id({"id": c["package_id"], "name": c["name"], "version": c["version"],
                  "source": None, "manifest_path": c["manifest_path"]})
    root = Path(c["workspace_root"])
    manifest = root / "tools/katana-parity-check/Cargo.toml"
    if (not root.is_absolute() or c["manifest_path"] != str(manifest)
            or c["root_manifest_path"] != str(root / "Cargo.toml")
            or c["source_seal_sha256"] != expected_binding["source_seal_sha256"]
            or c["context"] != "target" or E.msrv(c["metadata_rust_version"]) != "known"):
        raise ValueError("consumer local identity/MSRV/source seal mismatch")
    members, features, target = c["workspace_members"], c["features"], c["target"]
    if (not isinstance(members, list) or not all(isinstance(m, str) for m in members)
            or len(members) != len(set(members)) or c["package_id"] not in members):
        raise ValueError("consumer exact ID not in workspace_members")
    if (not isinstance(features, list) or not all(isinstance(f, str) for f in features)
            or features != sorted(set(features))):
        raise ValueError("consumer simultaneous features invalid")
    if (not isinstance(target, dict) or target.get("name") != c["name"]
            or target.get("kind") != ["bin"] or target.get("crate_types") != ["bin"]
            or target.get("src_path") != str(manifest.parent / "src/main.rs")
            or target.get("required-features", []) != []):
        raise ValueError("consumer normal ungated bin/main.rs target required")
    if "checksum" in c or "archive" in c:
        raise ValueError("local consumer must not require registry archive")
    return c


def build(full_metadata, metadata, lock, data, target, cfg, expected_binding):
    if target != NATIVE:
        raise ValueError("only fixed native target supported")
    facts = G.cfg_facts(cfg)
    native_cfg(facts)
    packages, nodes = graph.validate(metadata, lock, complete=False)
    graph.bind(graph.validate(full_metadata, lock, complete=True), (packages, nodes))
    graph.target_requirements(packages, nodes, target, facts)
    consumers = [p for p in packages.values() if p["name"] == "katana-parity-check"]
    if len(consumers) != 1:
        raise ValueError("SDK consumer not unique")
    consumer = consumers[0]
    local_consumer = consumer_record(full_metadata, metadata, consumer, nodes[consumer["id"]], expected_binding)
    graph.feature_requirements(consumer, nodes[consumer["id"]], packages, nodes,
                               target, facts, set(data["sdk"]))
    seeds = [edge["pkg"] for edge in nodes[consumer["id"]]["deps"]
             if packages[edge["pkg"]]["name"] in data["sdk"]
             and any(k.get("kind") is None and G.active_target(k.get("target"), target, facts)
                     for k in edge["dep_kinds"])]
    if len(seeds) != len(data["sdk"]) or len(set(seeds)) != len(seeds):
        raise ValueError("missing/duplicate SDK seeds")
    units, unknown, visited = {}, set(), set()
    work = [(pid, "target") for pid in seeds]
    while work:
        pid, context = work.pop()
        package, node = packages[pid], nodes[pid]
        graph.feature_requirements(package, node, packages, nodes, target, facts)
        library = [t for t in package["targets"] if set(t["kind"]) & LIBRARIES]
        if len(library) != 1:
            raise ValueError("missing/ambiguous SDK library target")
        graph.dependency_name({"rename": None}, package)
        if "proc-macro" in library[0]["kind"]:
            context = "host"
        if (pid, context) in visited:
            continue
        visited.add((pid, context))
        if E.msrv(package.get("rust_version")) == "unknown":
            unknown.add(f"{package['name']}@{package['version']}:metadata")
        if package.get("source") != E.REGISTRY:
            raise ValueError("SDK compile source must be published registry identity")
        manifest = package["manifest_path"]
        if not Path(manifest).is_absolute():
            raise ValueError("manifest must be absolute")
        custom = [t for t in package["targets"] if t["kind"] == ["custom-build"]]
        if len(custom) > 1:
            raise ValueError("duplicate custom-build target")
        for crate in library + custom:
            unit = {"package_id": pid, "name": package["name"], "version": package["version"],
                    "source": package["source"], "checksum": lock[E.identity(package)]["checksum"],
                    "metadata_rust_version": package.get("rust_version"),
                    "manifest_path": manifest, "target": deepcopy(crate),
                    "features": sorted(node["features"]),
                    "context": "host" if crate in custom else context}
            units[key(unit)] = unit
        for edge in node["deps"]:
            for kind in edge["dep_kinds"]:
                if kind.get("kind") not in (None, "build"):
                    continue
                if G.active_target(kind.get("target"), target, facts):
                    work.append((edge["pkg"], "host" if kind.get("kind") == "build" else context))
    result = {"schema": "kle-sdk-msrv-plan-v1", "binding": binding(expected_binding), "contract_id": data["id"],
              "host": NATIVE, "target": NATIVE, "unknown_msrv": sorted(unknown),
              "units": [units[k] for k in sorted(units)], "consumer": local_consumer,
              "ancillary_catalog": ancillary_catalog(packages, nodes, metadata["workspace_members"],
                  metadata["workspace_root"], lock, target, facts, expected_binding)}
    return validate(result, expected_binding)


def validate(plan, expected_binding):
    if (not isinstance(plan, dict) or plan.get("schema") != "kle-sdk-msrv-plan-v1"
            or binding(plan.get("binding")) != binding(expected_binding)
            or plan.get("host") != NATIVE or plan.get("target") != NATIVE):
        raise ValueError("plan schema/native/binding mismatch")
    validate_consumer(plan.get("consumer"), expected_binding)
    validate_catalog(plan, expected_binding)
    units = plan.get("units")
    if (not isinstance(units, list) or not units or not all(isinstance(u, dict) for u in units)
            or len({key(u) for u in units}) != len(units)):
        raise ValueError("missing/duplicate plan units")
    unknown = plan.get("unknown_msrv")
    if (not isinstance(unknown, list) or not all(isinstance(s, str) for s in unknown)
            or unknown != sorted(set(unknown))):
        raise ValueError("invalid plan unknown diagnostics")
    derived_unknown, identities, logical = set(), {}, set()
    for u in units:
        if not isinstance(u.get("target"), dict) or not isinstance(u.get("features"), list):
            raise ValueError("invalid plan target/features shape")
        if u["context"] not in ("host", "target") or u["source"] != E.REGISTRY:
            raise ValueError("invalid plan context/source")
        E.package_id({"id": u["package_id"], "name": u["name"], "version": u["version"], "source": u["source"]})
        identity = (u["name"], u["version"], u["source"], u["checksum"],
                    u["manifest_path"], u["metadata_rust_version"])
        if identities.setdefault(u["package_id"], identity) != identity:
            raise ValueError("inconsistent package plan identity")
        if E.msrv(u["metadata_rust_version"]) == "unknown":
            derived_unknown.add(f"{u['name']}@{u['version']}:metadata")
        logical_key = (u["package_id"], G.canonical_sha(u["target"]), tuple(u["features"]), u["context"])
        if logical_key in logical:
            raise ValueError("duplicate logical plan unit")
        logical.add(logical_key)
        if not re.fullmatch(r"[0-9a-f]{64}", u["checksum"]):
            raise ValueError("invalid plan checksum")
        if (not all(isinstance(f, str) for f in u["features"])
                or u["features"] != sorted(set(u["features"]))):
            raise ValueError("invalid plan simultaneous features")
        t = u["target"]
        for field in ("kind", "crate_types"):
            if (not isinstance(t.get(field), list) or not t[field]
                    or not all(isinstance(v, str) for v in t[field]) or len(set(t[field])) != len(t[field])):
                raise ValueError("invalid plan target kind/crate_types")
        if (not isinstance(t.get("src_path"), str) or not Path(t["src_path"]).is_absolute()
                or not isinstance(u.get("manifest_path"), str) or not Path(u["manifest_path"]).is_absolute()):
            raise ValueError("invalid plan manifest/source path")
        if not isinstance(t["name"], str) or not t["name"].replace("-", "_").isidentifier():
            raise ValueError("invalid plan target name")
        if t["kind"] == ["custom-build"]:
            if t["name"] != "build-script-build" or t["crate_types"] != ["bin"] or u["context"] != "host":
                raise ValueError("invalid custom-build plan")
        elif not set(t["kind"]).issubset(LIBRARIES) or not t["kind"] or not t["name"].isidentifier():
            raise ValueError("invalid library plan")
        if "proc-macro" in t["kind"] and u["context"] != "host":
            raise ValueError("proc-macro must be host")
    if sorted(derived_unknown) != unknown:
        raise ValueError("unknown diagnostics not independently derived metadata None")
    return plan
