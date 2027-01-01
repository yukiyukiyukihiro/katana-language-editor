"""Cargo.lock readers kept separate from registry archive verification."""

import re
import tomllib
from pathlib import Path


def identity(package):
    return package["name"], package["version"], package.get("source")


def lock_packages(path):
    result = {}
    for package in tomllib.loads(Path(path).read_text(encoding="utf-8")).get("package", []):
        key = identity(package)
        if key in result:
            raise ValueError(f"duplicate lock identity: {key}")
        result[key] = package
    return result


def dependency(text, packages):
    fields = text.split(" ", 2)
    if len(fields) > 2 and not (fields[2].startswith("(") and fields[2].endswith(")")):
        raise ValueError(f"malformed lock dependency: {text}")
    matches = [key for key in packages if key[0] == fields[0]
               and (len(fields) < 2 or key[1] == fields[1])
               and (len(fields) < 3 or lock_source_matches(key[2], fields[2][1:-1]))]
    if len(matches) != 1:
        raise ValueError(f"ambiguous/dangling lock dependency: {text}")
    return matches[0]


def lock_source_matches(resolved, reference):
    if resolved == reference:
        return True
    # Cargo.lockのGit依存辺はcommit suffixを省略するが、URL/queryは変えない。
    if not isinstance(resolved, str) or not reference.startswith("git+") or "#" in reference:
        return False
    base, separator, commit = resolved.rpartition("#")
    return separator == "#" and base == reference and re.fullmatch(r"[0-9a-f]{40}", commit) is not None
