"""Source closure enumeration without Git, imports, or generated output."""

import os
from pathlib import Path

from .common import InventoryError, safe_path

EXCLUDED = {"__pycache__", ".pytest_cache", ".mypy_cache", ".ruff_cache",
            ".cache", "cache", "caches", "target", "tmp", "temp", ".git"}


def checked(root: Path, path: Path) -> Path:
    checked_name(root, path)
    return path


def checked_name(root: Path, path: Path) -> str:
    # 一度照合した構成要素から検査・並べ替え・記録に共通の名前を作る。
    prefix = root.parts
    parts = path.parts
    if parts[:len(prefix)] != prefix:
        raise InventoryError(f"source outside root: {path}")
    relative = parts[len(prefix):]
    name = "/".join(relative)
    if not safe_path(name):
        raise InventoryError(f"unsafe source path: {path}")
    current = os.fspath(root)
    for part in relative:
        current = os.path.join(current, part)
        if os.path.islink(current):
            raise InventoryError(f"symlink in source scope: {current}")
    if not path.resolve().is_relative_to(root):
        raise InventoryError(f"source outside root: {path}")
    return name


def source_files(root: Path) -> list[Path]:
    return [path for _, path in source_entries(root)]


def source_entries(root: Path) -> list[tuple[str, Path]]:
    if not checked(root, root / "scripts/testing").is_dir():
        raise InventoryError("missing scripts/testing")
    files = {}
    # 検査が読む非Python入力も含め、suffixによる黙示的な欠落を防ぐ。
    for prefix in ("scripts", ".github/workflows", ".github/actions", ".github/scripts",
                   "tools/katana-authoring-oracle"):
        start = checked(root, root / prefix)
        if not start.exists():
            continue
        for current, dirs, names in os.walk(start, followlinks=False,
                                             onerror=lambda error: fail_walk(error)):
            directory = Path(current)
            for name in dirs:
                checked(root, directory / name)
            dirs[:] = [name for name in dirs if name not in EXCLUDED]
            for name in names:
                path = directory / name
                relative = checked_name(root, path)
                if not path.is_file():
                    raise InventoryError(f"non-file in source scope: {path}")
                files[relative] = path
    for name in ("Justfile", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml",
                 ".gitignore", "docs/v0-1-0-runner-test-platform-design.md"):
        path = root / name
        relative = checked_name(root, path)
        if path.exists():
            if not path.is_file():
                raise InventoryError(f"non-file input: {path}")
            files[relative] = path
    return sorted(files.items())


def fail_walk(error):
    raise InventoryError(f"source enumeration failed: {error}") from error
