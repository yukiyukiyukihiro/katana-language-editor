"""Current checkout closure; historical source hashes remain separate."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import tomllib

from .contract import require, strict_json

PREFIXES = ("crates", "tools", "scripts", ".github/workflows", ".github/actions",
            ".github/scripts", "openspec")
FILES = ("Cargo.toml", "Cargo.lock", "Justfile", "rust-toolchain.toml", ".gitignore")
EXCLUDED = {"target", "tmp", ".git", "__pycache__", ".pytest_cache", ".ruff_cache"}


def packed(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def head(root):
    value = subprocess.run(["git", "rev-parse", "HEAD"], cwd=root,
                           check=True, stdout=subprocess.PIPE).stdout.decode().strip()
    require(len(value) == 40 and all(c in "0123456789abcdef" for c in value), "invalid HEAD")
    return value


def regular(root, path):
    require(not path.is_absolute() and ".." not in path.parts, "unsafe source path")
    current = root
    for part in path.parts:
        current /= part
        require(not current.is_symlink(), "symlink source")
    require(current.is_file(), f"missing source: {path}")
    return current


def snapshot(root):
    paths = set()
    for prefix in PREFIXES:
        start = root / prefix
        require(start.is_dir() and not start.is_symlink(), "missing source tree")
        for current, directories, names in os.walk(start, followlinks=False,
                                                    onerror=lambda error: fail(error)):
            directory = Path(current)
            for name in directories + names:
                require(not (directory / name).is_symlink(), "symlink in closure")
            directories[:] = [name for name in directories if name not in EXCLUDED]
            paths.update((directory / name).relative_to(root) for name in names)
    paths.update(Path(name) for name in FILES if (root / name).exists())
    require(Path("Cargo.lock") in paths, "locked source required")
    return {path.as_posix(): digest(regular(root, path).read_bytes()) for path in sorted(paths)}


def fail(error):
    raise error


def feature_policy(document):
    require(isinstance(document, dict), "invalid package metadata")
    features = document.get("features")
    expected = {
        "default": [],
        "native-acceptance": ["katana-ui-core/native-ime-evidence"],
    }
    require(features == expected, "D2 requires the exact native feature table")


def inputs(root):
    directory = root / "scripts/testing/d2_native"
    base = strict_json((directory / "base25.json").read_bytes())
    extra = strict_json((directory / "supplements.json").read_bytes())
    feature_policy(tomllib.loads((root / "tools/kle-storybook/Cargo.toml").read_text()))
    for path in extra["source_paths"]:
        regular(root, Path(path))
    sources = snapshot(root)
    return base, extra, sources
