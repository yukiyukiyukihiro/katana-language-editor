"""Validate resolved Cargo metadata and lockfile entries for KUC."""

from __future__ import annotations

from kuc_release_policy import (
    APPROVED_VERSION,
    CHECKSUM_PATTERN,
    CRATES_IO_SOURCES,
    DEPENDENCY,
    PolicyError,
)


def validate_metadata(metadata: object, lockfile: object) -> None:
    if not isinstance(metadata, dict):
        raise PolicyError("cargo metadata output must be a JSON object.")
    packages = metadata.get("packages")
    if not isinstance(packages, list):
        raise PolicyError("cargo metadata output is missing the packages array.")

    members = metadata.get("workspace_members")
    resolve = metadata.get("resolve")
    nodes = resolve.get("nodes") if isinstance(resolve, dict) else None
    lock_packages = lockfile.get("package") if isinstance(lockfile, dict) else None
    if not isinstance(members, list) or not isinstance(nodes, list):
        raise PolicyError("cargo metadata output is missing workspace members or resolved dependency edges.")
    if not isinstance(lock_packages, list):
        raise PolicyError("Cargo.lock is missing its package array.")

    package_by_id: dict[str, dict[str, object]] = {}
    kuc_metadata_packages = []
    for package in packages:
        if not isinstance(package, dict) or not isinstance(package.get("id"), str):
            raise PolicyError("cargo metadata contains a package without a valid id.")
        package_by_id[package["id"]] = package
        if package.get("name") == DEPENDENCY:
            kuc_metadata_packages.append(package)
    if len(kuc_metadata_packages) != 1:
        raise PolicyError(f"cargo metadata must contain exactly one {DEPENDENCY} package.")
    node_by_id: dict[str, dict[str, object]] = {}
    for node in nodes:
        if not isinstance(node, dict) or not isinstance(node.get("id"), str):
            raise PolicyError("cargo metadata contains an invalid resolve node.")
        node_by_id[node["id"]] = node

    kuc_lock_entries = [
        entry for entry in lock_packages
        if isinstance(entry, dict) and entry.get("name") == DEPENDENCY
    ]
    if len(kuc_lock_entries) != 1:
        raise PolicyError(f"Cargo.lock must contain exactly one {DEPENDENCY} package entry.")
    locked = kuc_lock_entries[0]
    checksum = locked.get("checksum")
    if (locked.get("version") != APPROVED_VERSION or locked.get("source") not in CRATES_IO_SOURCES
            or not isinstance(checksum, str) or CHECKSUM_PATTERN.fullmatch(checksum) is None):
        raise PolicyError(f"Cargo.lock does not contain the canonical {DEPENDENCY} {APPROVED_VERSION} package and valid checksum.")

    found = False
    consumers = 0
    for package in packages:
        if not isinstance(package, dict) or not isinstance(package.get("name"), str):
            raise PolicyError("cargo metadata contains an invalid package entry.")
        dependencies = package.get("dependencies")
        if not isinstance(dependencies, list):
            raise PolicyError(f"cargo metadata dependencies are invalid for {package['name']}.")
        consumer_dependencies = []
        for dependency in dependencies:
            if not isinstance(dependency, dict) or not isinstance(dependency.get("name"), str):
                raise PolicyError(f"cargo metadata contains an invalid dependency for {package['name']}.")
            if dependency["name"] != DEPENDENCY:
                continue
            found = True
            consumer_dependencies.append(dependency)
            if dependency.get("req") != f"={APPROVED_VERSION}":
                raise PolicyError(
                    f"{package['name']} must require {DEPENDENCY} at the approved exact pin ={APPROVED_VERSION}."
                )
            source = dependency.get("source")
            if not isinstance(source, str) or source not in CRATES_IO_SOURCES:
                raise PolicyError(
                    f"{package['name']} declares {DEPENDENCY} from a non-crates.io source: {source!r}."
                )
        if package.get("id") not in members or not consumer_dependencies:
            continue
        consumers += 1
        node = node_by_id.get(package["id"])
        edges = node.get("deps") if isinstance(node, dict) else None
        if not isinstance(edges, list):
            raise PolicyError(f"cargo metadata has no resolved dependency edges for {package['name']}.")
        resolved = []
        for edge in edges:
            if not isinstance(edge, dict) or not isinstance(edge.get("name"), str):
                raise PolicyError(f"cargo metadata contains an invalid resolved edge for {package['name']}.")
            target = package_by_id.get(edge.get("pkg"))
            if edge["name"] == DEPENDENCY or (isinstance(target, dict) and target.get("name") == DEPENDENCY):
                resolved.append(target)
        if len(resolved) != 1:
            raise PolicyError(f"{package['name']} must resolve exactly one {DEPENDENCY} package.")
        target = resolved[0]
        if (not isinstance(target, dict) or target.get("name") != DEPENDENCY
                or target.get("version") != APPROVED_VERSION or target.get("source") not in CRATES_IO_SOURCES
                or target.get("version") != locked.get("version")
                or target.get("source") != locked.get("source")):
            raise PolicyError(f"{package['name']} resolves {DEPENDENCY} to a non-canonical package.")

    if not found or consumers == 0:
        raise PolicyError(f"cargo metadata found no workspace consumer of {DEPENDENCY}.")
