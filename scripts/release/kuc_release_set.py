#!/usr/bin/env python3
"""Validate the approved KUC registry dependency used by KLE releases."""

from __future__ import annotations

import argparse
import json
import pathlib
import subprocess
import sys
import tomllib
from kuc_release_metadata import validate_metadata
from kuc_release_policy import (
    APPROVED_VERSION,
    CRATES_IO_SOURCES,
    DEPENDENCY,
    PolicyError,
    REQUIRED_FEATURES,
)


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
