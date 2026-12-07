"""Source closure enumeration without Git, imports, or generated output."""

import os
from pathlib import Path

from .common import InventoryError, safe_path

EXCLUDED = {"__pycache__", ".pytest_cache", ".mypy_cache", ".ruff_cache",
            ".cache", "cache", "caches", "target", "tmp", "temp", ".git"}


def checked(root: Path, path: Path) -> Path:
    relative = path.relative_to(root)
    if not safe_path(relative.as_posix()):
        raise InventoryError(f"unsafe source path: {path}")
    current = os.fspath(root)
    for part in relative.parts:
        current = os.path.join(current, part)
        if os.path.islink(current):
            raise InventoryError(f"symlink in source scope: {current}")
    if not path.resolve().is_relative_to(root):
        raise InventoryError(f"source outside root: {path}")
    return path


def source_files(root: Path) -> list[Path]:
    if not checked(root, root / "scripts/testing").is_dir():
        raise InventoryError("missing scripts/testing")
    files = set()
    # 検査が読む非Python入力も含め、suffixによる黙示的な欠落を防ぐ。
    for prefix in ("scripts", ".github/workflows", "tools/katana-authoring-oracle"):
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
                path = checked(root, directory / name)
                if not path.is_file():
                    raise InventoryError(f"non-file in source scope: {path}")
                files.add(path)
    for name in ("Justfile", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml",
                 ".gitignore", "docs/v0-1-0-runner-test-platform-design.md"):
        path = checked(root, root / name)
        if path.exists():
            if not path.is_file():
                raise InventoryError(f"non-file input: {path}")
            files.add(path)
    return sorted(files, key=lambda path: path.relative_to(root).as_posix())


def fail_walk(error):
    raise InventoryError(f"source enumeration failed: {error}") from error
