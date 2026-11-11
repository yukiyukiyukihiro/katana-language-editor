#!/usr/bin/env python3
"""Create and verify a sanitized Git seed for isolated KatanA tests."""

import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path


REVISION_PATTERN = re.compile(r"[0-9a-f]{40}\Z")


class SeedError(Exception):
    pass


def git_environment():
    environment = {
        key: value for key, value in os.environ.items() if not key.startswith("GIT_")
    }
    environment.update(
        {
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_CONFIG_GLOBAL": os.devnull,
            "GIT_CONFIG_SYSTEM": os.devnull,
            "GIT_TERMINAL_PROMPT": "0",
            "GIT_OPTIONAL_LOCKS": "0",
            "GIT_NO_REPLACE_OBJECTS": "1",
        }
    )
    return environment


def git(path, *arguments, check=True):
    command = [
        "git", "-c", "core.longpaths=true", "-c", f"safe.directory={path}",
        "-C", str(path), *arguments,
    ]
    result = subprocess.run(
        command,
        env=git_environment(),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        check=False,
    )
    if check and result.returncode:
        detail = result.stderr.strip() or result.stdout.strip()
        raise SeedError(f"git {arguments[0]} failed: {detail}")
    return result


def read_manifest(path):
    try:
        manifest = json.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, UnicodeError, json.JSONDecodeError) as error:
        raise SeedError(f"cannot read manifest: {error}") from error
    if not isinstance(manifest, dict):
        raise SeedError("manifest must be a JSON object")
    if manifest.get("schema_version") != "1":
        raise SeedError('manifest schema_version must be "1"')
    revision = manifest.get("katana_revision")
    if not isinstance(revision, str) or not REVISION_PATTERN.fullmatch(revision):
        raise SeedError("katana_revision must be 40 lowercase hexadecimal characters")
    return revision


def canonical_source(path, revision):
    try:
        source = Path(path).resolve(strict=True)
    except (OSError, RuntimeError) as error:
        raise SeedError(f"source does not exist or cannot be canonicalized: {error}") from error
    if not source.is_dir():
        raise SeedError("source must be a Git working-tree directory")
    root = git(source, "rev-parse", "--show-toplevel").stdout.strip()
    if Path(root).resolve() != source:
        raise SeedError("source must be the canonical Git root")
    exists = git(source, "cat-file", "-e", f"{revision}^{{commit}}", check=False)
    if exists.returncode:
        raise SeedError(f"fixed commit is unavailable in source: {revision}")
    tree = git(source, "rev-parse", f"{revision}^{{tree}}").stdout.strip()
    return source, tree


def destination_parent(path, source):
    destination = Path(os.path.abspath(path))
    if os.path.lexists(destination):
        raise SeedError("destination already exists")
    parent = destination.parent
    try:
        canonical_parent = parent.resolve(strict=True)
    except (OSError, RuntimeError) as error:
        raise SeedError(f"destination parent must already exist: {error}") from error
    if not canonical_parent.is_dir():
        raise SeedError("destination parent must be a directory")
    canonical_destination = canonical_parent / destination.name
    try:
        canonical_destination.relative_to(source)
    except ValueError:
        return canonical_destination
    raise SeedError("destination must not be inside the source repository")


def verify_seed(seed, revision):
    try:
        seed = Path(seed).resolve(strict=True)
    except (OSError, RuntimeError) as error:
        raise SeedError(f"seed does not exist or cannot be canonicalized: {error}") from error
    if not seed.is_dir():
        raise SeedError("seed must be a Git working-tree directory")
    git_directory = seed / ".git"
    if git_directory.is_symlink() or not git_directory.is_dir():
        raise SeedError("seed must have an in-place .git directory")
    root = git(seed, "rev-parse", "--show-toplevel").stdout.strip()
    if Path(root).resolve() != seed:
        raise SeedError("seed must be the canonical Git root")
    head = git(seed, "rev-parse", "HEAD").stdout.strip()
    if head != revision:
        raise SeedError("seed HEAD does not match the fixed revision")
    symbolic_head = git(seed, "symbolic-ref", "-q", "HEAD", check=False)
    if symbolic_head.returncode == 0:
        raise SeedError("seed HEAD must be detached")
    if symbolic_head.returncode != 1:
        detail = symbolic_head.stderr.strip() or symbolic_head.stdout.strip()
        raise SeedError(f"cannot verify detached HEAD: {detail}")
    replace_refs = git(
        seed, "for-each-ref", "--format=%(refname)", "refs/replace"
    ).stdout
    if replace_refs:
        raise SeedError("seed contains Git replace refs")
    grafts = git_directory / "info" / "grafts"
    if os.path.lexists(grafts):
        raise SeedError("seed contains Git grafts")
    if git(seed, "status", "--porcelain", "--untracked-files=all").stdout:
        raise SeedError("seed has tracked changes or untracked files")
    ignored = git(
        seed, "ls-files", "--others", "--ignored", "--exclude-standard", "-z"
    ).stdout
    if ignored:
        raise SeedError("seed contains ignored files")
    remotes = git(seed, "remote").stdout
    if remotes:
        raise SeedError("seed has configured remotes")
    alternates = seed / ".git" / "objects" / "info" / "alternates"
    if alternates.exists() or alternates.is_symlink():
        raise SeedError("seed uses Git object alternates")
    tree = git(seed, "rev-parse", "HEAD^{tree}").stdout.strip()
    return {"head": head, "tree": tree, "seed": str(seed)}


def validate(manifest_path, source_path):
    revision = read_manifest(manifest_path)
    source, tree = canonical_source(source_path, revision)
    return {"source": str(source), "revision": revision, "tree": tree}


def materialize(manifest_path, source_path, destination_path):
    validated = validate(manifest_path, source_path)
    source = Path(validated["source"])
    destination = destination_parent(destination_path, source)
    destination.mkdir()
    git(
        destination,
        "-c",
        "init.defaultBranch=seed",
        "init",
        "--template=",
        "--object-format=sha1",
        "--quiet",
    )
    git(destination, "fetch", "--depth=1", "--no-tags", str(source), validated["revision"])
    git(destination, "switch", "--detach", "FETCH_HEAD")
    result = verify_seed(destination, validated["revision"])
    if result["tree"] != validated["tree"]:
        raise SeedError("materialized tree differs from source fixed commit")
    return {**validated, **result}


def main():
    parser = argparse.ArgumentParser()
    subparsers = parser.add_subparsers(dest="operation", required=True)
    for operation in ("validate", "materialize", "verify"):
        command = subparsers.add_parser(operation)
        command.add_argument("--manifest", required=True)
        if operation in ("validate", "materialize"):
            command.add_argument("--source", required=True)
        if operation == "materialize":
            command.add_argument("--destination", required=True)
        if operation == "verify":
            command.add_argument("--seed", required=True)
    arguments = parser.parse_args()
    try:
        if arguments.operation == "validate":
            result = validate(arguments.manifest, arguments.source)
        elif arguments.operation == "materialize":
            result = materialize(
                arguments.manifest, arguments.source, arguments.destination
            )
        else:
            result = verify_seed(arguments.seed, read_manifest(arguments.manifest))
        print(json.dumps(result, sort_keys=True))
    except (SeedError, OSError, subprocess.SubprocessError) as error:
        print(f"reference_seed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
