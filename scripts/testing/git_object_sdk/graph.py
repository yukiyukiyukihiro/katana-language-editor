"""Validate public Cargo metadata without treating a target graph as a lock."""

import re

from . import evidence as E, generation as G
from .graph_support import (bind, declaration_edges, dependency_name, feature_requirements,
                            matches_declaration, target_requirements)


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
