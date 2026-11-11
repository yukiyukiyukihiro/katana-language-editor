#!/usr/bin/env python3
"""Validate the approved KUC registry dependency used by KLE releases."""

from __future__ import annotations

import argparse
import json
import pathlib
import subprocess
import sys
import tomllib
import re


DEPENDENCY = "katana-ui-core"
APPROVED_VERSION = "0.6.1"
REQUIRED_FEATURES = frozenset({"egui", "text-raster"})
CRATES_IO_SOURCES = frozenset({
    "registry+https://github.com/rust-lang/crates.io-index",
    "sparse+https://index.crates.io/",
})
CHECKSUM_PATTERN = re.compile(r"^[0-9a-f]{64}$")


class PolicyError(ValueError):
    """Raised when a KUC release dependency violates the approved policy."""


def validate_manifest(document: object) -> tuple[str, str]:
    if not isinstance(document, dict):
        raise PolicyError("Cargo.toml must contain a TOML table.")

    workspace = document.get("workspace")
    if not isinstance(workspace, dict):
        raise PolicyError("Cargo.toml is missing [workspace].")
    dependencies = workspace.get("dependencies")
    if not isinstance(dependencies, dict):
        raise PolicyError("Cargo.toml is missing [workspace.dependencies].")

    declaration = dependencies.get(DEPENDENCY)
    if not isinstance(declaration, dict):
        raise PolicyError(f"{DEPENDENCY} must be declared as a table dependency.")

    version = declaration.get("version")
    if not isinstance(version, str):
        raise PolicyError(f"{DEPENDENCY}.version must be a string.")
    if version != f"={APPROVED_VERSION}":
        raise PolicyError(
            f"{DEPENDENCY} must match the approved exact pin ={APPROVED_VERSION}; got {version!r}."
        )

    features = declaration.get("features")
    if not isinstance(features, list) or any(not isinstance(feature, str) for feature in features):
        raise PolicyError(f"{DEPENDENCY}.features must be an array of strings.")
    missing = REQUIRED_FEATURES.difference(features)
    if missing:
        raise PolicyError(f"{DEPENDENCY} is missing required features: {sorted(missing)}.")

    for key in ("path", "git"):
        if key in declaration:
            if not isinstance(declaration[key], str):
                raise PolicyError(f"{DEPENDENCY}.{key} must be a string when present.")
            raise PolicyError(f"{DEPENDENCY} may not use {key}; use the approved crates.io release.")

    if "registry" in declaration:
        registry = declaration["registry"]
        if not isinstance(registry, str):
            raise PolicyError(f"{DEPENDENCY}.registry must be a string when present.")
        if registry != "crates-io":
            raise PolicyError(f"{DEPENDENCY} must use crates.io, not registry {registry!r}.")

    if "package" in declaration:
        package = declaration["package"]
        if not isinstance(package, str) or package != DEPENDENCY:
            raise PolicyError(f"{DEPENDENCY}.package must be {DEPENDENCY!r} when present.")

    for key in ("optional", "default-features"):
        if key in declaration and not isinstance(declaration[key], bool):
            raise PolicyError(f"{DEPENDENCY}.{key} must be a boolean when present.")

    return DEPENDENCY, APPROVED_VERSION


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


def read_manifest(path: pathlib.Path) -> dict[str, object]:
    try:
        with path.open("rb") as manifest_file:
            document = tomllib.load(manifest_file)
    except (OSError, tomllib.TOMLDecodeError) as error:
        raise PolicyError(f"cannot read Cargo manifest {path}: {error}") from error
    return document


def read_workspace_metadata(manifest_path: pathlib.Path) -> dict[str, object]:
    manifest_path = manifest_path.resolve()
    try:
        result = subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--locked",
             "--manifest-path", str(manifest_path)],
            cwd=manifest_path.parent,
            check=True,
            capture_output=True,
            text=True,
        )
        metadata = json.loads(result.stdout)
        lock_path = manifest_path.parent / "Cargo.lock"
        with lock_path.open("rb") as lock_file:
            lockfile = tomllib.load(lock_file)
        validate_metadata(metadata, lockfile)
    except (OSError, subprocess.CalledProcessError, json.JSONDecodeError) as error:
        stderr = getattr(error, "stderr", None)
        detail = stderr.strip() if isinstance(stderr, str) and stderr.strip() else str(error)
        raise PolicyError(f"failed to inspect locked workspace metadata: {detail}") from error
    except tomllib.TOMLDecodeError as error:
        raise PolicyError(f"cannot parse Cargo.lock: {error}") from error
    return metadata


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", required=True, type=pathlib.Path)
    args = parser.parse_args()

    try:
        package, version = validate_manifest(read_manifest(args.manifest))
        read_workspace_metadata(args.manifest)
    except PolicyError as error:
        print(error, file=sys.stderr)
        return 1

    print(f"{package}\t{version}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
