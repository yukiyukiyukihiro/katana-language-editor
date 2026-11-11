"""Validate public Cargo metadata without treating a target graph as a lock."""

import re

from . import evidence as E, generation as G


def dependency_name(declaration, destination):
    rename = declaration.get("rename")
    if rename is not None:
        if not isinstance(rename, str) or not rename:
            raise ValueError("invalid dependency rename")
        return rename.replace("-", "_")
    targets = destination.get("targets")
    if not isinstance(targets, list) or not all(isinstance(item, dict) for item in targets):
        raise ValueError("missing/invalid dependency library targets")
    library_kinds = {"lib", "rlib", "dylib", "staticlib", "cdylib", "proc-macro"}
    other_kinds = {"bin", "example", "test", "bench", "custom-build"}
    libraries = []
    for item in targets:
        kinds = item.get("kind")
        if (not isinstance(kinds, list) or not kinds or not all(isinstance(kind, str) for kind in kinds)
                or len(kinds) != len(set(kinds)) or set(kinds) - library_kinds - other_kinds):
            raise ValueError("invalid dependency target kind shape")
        if set(kinds) & library_kinds:
            if set(kinds) - library_kinds:
                raise ValueError("mixed library/non-library dependency target kinds")
            libraries.append(item)
    if (len(libraries) != 1 or not isinstance(libraries[0].get("name"), str)
            or not libraries[0]["name"].isidentifier()):
        raise ValueError("missing/ambiguous dependency library target name")
    return libraries[0]["name"]


def matches_declaration(declaration, edge, kind, destination):
    return (declaration["name"] == destination["name"]
            and declaration.get("kind") == kind.get("kind")
            and declaration.get("target") == kind.get("target")
            and edge["name"] == dependency_name(declaration, destination))


def validate(metadata, after, complete):
    packages = E.unique(metadata["packages"], "id")
    nodes = E.unique(metadata["resolve"]["nodes"], "id")
    identities = {}
    for pid, package in packages.items():
        E.package_id(package)
        key = E.identity(package)
        if key in identities:
            raise ValueError(f"duplicate metadata package identity: {key}")
        identities[key] = pid
        if key not in after:
            raise ValueError(f"metadata identity absent from after-lock: {key}")
        checksum = after[key].get("checksum")
        if package.get("source") == E.REGISTRY and (not isinstance(checksum, str) or not re.fullmatch(r"[0-9a-f]{64}", checksum)):
            raise ValueError(f"invalid after-lock registry checksum: {key}")
        if "checksum" in package and package["checksum"] != checksum:
            raise ValueError(f"metadata/lock checksum mismatch: {key}")
    if complete and set(after) != set(identities):
        raise ValueError("incomplete full metadata package coverage of after-lock identities")
    if set(nodes) != set(packages):
        raise ValueError("metadata package/resolve node coverage disagreement")
    lock_edges = {key: {E.dependency(value, after) for value in item.get("dependencies", [])}
                  for key, item in after.items()}
    for pid, node in nodes.items():
        package = packages[pid]
        key = E.identity(package)
        features = node.get("features")
        if (not isinstance(features, list) or not all(isinstance(feature, str) for feature in features)
                or len(features) != len(set(features))):
            raise ValueError("missing/duplicate resolved feature union")
        declarations = package["dependencies"]
        seen = set()
        actual_edges = set()
        for edge in node["deps"]:
            if edge["pkg"] not in packages or edge["pkg"] not in nodes:
                raise ValueError(f"dangling metadata normal/dependency edge: {edge['pkg']}")
            target = E.identity(packages[edge["pkg"]])
            actual_edges.add(target)
            if target not in lock_edges[key]:
                raise ValueError(f"metadata dependency edge absent from lock: {key} -> {target}")
            kinds = edge.get("dep_kinds")
            if not isinstance(kinds, list) or not kinds:
                raise ValueError("missing metadata dep_kinds")
            for kind in kinds:
                if kind.get("kind") not in (None, "build", "dev"):
                    raise ValueError("unknown dependency kind")
                identity = (edge["name"], edge["pkg"], kind.get("kind"), kind.get("target"))
                if identity in seen:
                    raise ValueError("duplicate resolved dependency edge/kind")
                seen.add(identity)
                matching = [dep for dep in declarations
                            if matches_declaration(dep, edge, kind, packages[edge["pkg"]])]
                if not matching:
                    raise ValueError("resolved edge/declaration kind disagreement")
        for declaration in declarations:
            if (declaration.get("kind") in (None, "build") and not declaration.get("optional", False)
                    and (complete or declaration.get("target") is None)):
                if not declaration_edges(declaration, node, packages):
                    raise ValueError("omitted mandatory normal/build dependency edge")
        if complete and actual_edges != lock_edges[key]:
            raise ValueError(f"full graph lock edge coverage disagreement: {key}")
        legacy = node.get("dependencies")
        if legacy is not None and (len(legacy) != len(set(legacy)) or set(legacy) != {edge["pkg"] for edge in node["deps"]}):
            raise ValueError("metadata legacy dependencies/deps disagreement")
    return packages, nodes


def declaration_edges(declaration, node, packages):
    return [edge for edge in node["deps"]
            if any(matches_declaration(declaration, edge, kind, packages[edge["pkg"]])
                    for kind in edge["dep_kinds"])]


def target_requirements(packages, nodes, target, facts):
    for pid, package in packages.items():
        for declaration in package["dependencies"]:
            if declaration.get("kind") not in (None, "build"):
                continue
            active = G.active_target(declaration.get("target"), target, facts)
            edges = declaration_edges(declaration, nodes[pid], packages)
            if active and not declaration.get("optional", False) and not edges:
                raise ValueError("omitted mandatory target normal/build dependency edge")
            # 同じ解決先の非選択dep_kindsも保存metadataに残るため、存在だけで拒否しない。


def feature_requirements(package, node, packages, nodes, target, facts, dependency_names=None):
    definitions = package.get("features")
    if not isinstance(definitions, dict):
        raise ValueError("missing package feature definitions in SDK closure")
    enabled = set(node["features"])
    active = set()
    required = {}
    declarations = [dep for dep in package["dependencies"] if dep.get("kind") in (None, "build")
                    and (dependency_names is None or dep["name"] in dependency_names)
                    and G.active_target(dep.get("target"), target, facts)]
    aliases = {dep.get("rename") or dep["name"] for dep in package["dependencies"]}
    optional_aliases = {dep.get("rename") or dep["name"] for dep in package["dependencies"] if dep.get("optional", False)}
    active.update(dep.get("rename") or dep["name"] for dep in declarations if not dep.get("optional", False))
    for dep in declarations:
        if declaration_edges(dep, node, packages):
            active.add(dep.get("rename") or dep["name"])
    weak = []
    for feature in enabled:
        rules = definitions.get(feature)
        if not isinstance(rules, list) or not all(isinstance(rule, str) for rule in rules):
            raise ValueError("missing/invalid enabled feature definition in SDK closure")
        for rule in rules:
            if rule.startswith("dep:"):
                alias = rule[4:]
                if alias not in optional_aliases:
                    raise ValueError("unknown optional dependency feature activation")
                active.add(alias)
            elif "/" in rule:
                alias, requested = rule.split("/", 1)
                is_weak = alias.endswith("?")
                alias = alias.removesuffix("?")
                if alias not in aliases or not requested or "/" in requested:
                    raise ValueError("unknown dependency feature forwarding")
                if is_weak:
                    weak.append((alias, requested))
                else:
                    active.add(alias)
                    required.setdefault(alias, set()).add(requested)
            elif rule not in enabled:
                raise ValueError("required local feature missing from SDK union")
    for alias, feature in weak:
        if alias in active:
            required.setdefault(alias, set()).add(feature)
    for dep in declarations:
        alias = dep.get("rename") or dep["name"]
        if dep.get("optional", False) and alias not in active:
            continue
        edges = declaration_edges(dep, node, packages)
        if not edges:
            raise ValueError("omitted feature-activated SDK normal/build dependency edge")
        requested = dep.get("features")
        if (not isinstance(requested, list) or not all(isinstance(value, str) for value in requested)
                or type(dep.get("uses_default_features")) is not bool):
            raise ValueError("missing declaration feature/default policy")
        for edge in edges:
            destination = packages[edge["pkg"]]
            definitions = destination.get("features")
            if not isinstance(definitions, dict):
                raise ValueError("missing dependency feature definitions")
            expected = set(requested) | required.get(alias, set())
            if dep["uses_default_features"] and "default" in definitions:
                expected.add("default")
            if not expected.issubset(nodes[edge["pkg"]]["features"]):
                raise ValueError("required declaration/default/forwarded feature missing in SDK closure")


def bind(full, target):
    full_packages, full_nodes = full
    packages, nodes = target
    for pid, package in packages.items():
        if pid not in full_packages or package != full_packages[pid]:
            raise ValueError("target package identity/declaration absent or different in full graph")
        allowed = {(edge["name"], edge["pkg"], kind.get("kind"), kind.get("target"))
                   for edge in full_nodes[pid]["deps"] for kind in edge["dep_kinds"]}
        actual = {(edge["name"], edge["pkg"], kind.get("kind"), kind.get("target"))
                  for edge in nodes[pid]["deps"] for kind in edge["dep_kinds"]}
        if not actual.issubset(allowed):
            raise ValueError("target graph edge absent from full graph")
        features = nodes[pid].get("features")
        full_features = full_nodes[pid].get("features")
        if not isinstance(features, list) or not isinstance(full_features, list):
            raise ValueError("missing resolved feature union")
        if (not all(isinstance(value, str) for value in features + full_features)
                or len(features) != len(set(features)) or len(full_features) != len(set(full_features))
                or not set(features).issubset(full_features)):
            raise ValueError("target/full resolved feature union disagreement")
