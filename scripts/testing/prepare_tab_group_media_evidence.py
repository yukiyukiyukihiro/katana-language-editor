"""Prepare isolated retained roots for tab-group media evidence."""

from __future__ import annotations

import argparse
import os
import sys
import time
from pathlib import Path


def verbatim_windows_path(path: str) -> str:
    normalized = os.path.normpath(path)
    if normalized.startswith("\\\\?\\"):
        return normalized
    if normalized.startswith("\\\\"):
        return "\\\\?\\UNC\\" + normalized.lstrip("\\")
    return "\\\\?\\" + normalized


def prepared_path(value: str | None, default_name: str, token: str) -> Path:
    if value:
        path = Path(value).expanduser()
    else:
        path = Path("target") / "acceptance" / f"kle-tab-group-media-{token}" / default_name
    path = Path(os.path.abspath(os.fspath(path)))
    validate_output_path(path)
    if path.exists() or os.path.lexists(path):
        raise SystemExit(f"evidence directory already exists: {path}")
    return path


def validate_output_path(path: Path) -> None:
    value = str(path)
    if any(ord(character) < 0x20 or 0x7F <= ord(character) <= 0x9F for character in value):
        raise SystemExit("evidence path contains a control character")
    try:
        value.encode("utf-8")
    except UnicodeEncodeError:
        raise SystemExit("evidence path is not representable as UTF-8") from None


def validate_parent(path: Path) -> None:
    current = path.parent
    while not current.exists() and not os.path.lexists(current):
        current = current.parent
    if current.is_symlink() or not current.is_dir():
        raise SystemExit(f"evidence parent is not a safe directory: {current}")
    if current.resolve(strict=True) != current:
        raise SystemExit(f"evidence parent is not canonical: {current}")


def nested(left: Path, right: Path) -> bool:
    return left == right or left in right.parents or right in left.parents


def prepare_paths(values: tuple[str | None, ...], names: tuple[str, ...], token: str) -> tuple[Path, ...]:
    paths = tuple(prepared_path(value, name, token) for value, name in zip(values, names, strict=True))
    for index, path in enumerate(paths):
        if any(nested(path, other) for other in paths[index + 1 :]):
            raise SystemExit("tab-group media evidence directories must be separate")
    for path in paths:
        validate_parent(path)
    for path in paths:
        path.parent.mkdir(parents=True, exist_ok=True)
    for path in paths:
        if path.parent.is_symlink() or path.parent.resolve(strict=True) != path.parent:
            raise SystemExit(f"evidence parent is not canonical: {path.parent}")
    paths = tuple(path.parent.resolve(strict=True) / path.name for path in paths)
    for path in paths:
        validate_output_path(path)
    if os.name == "nt":
        return tuple(Path(verbatim_windows_path(str(path))) for path in paths)
    return paths


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--collapse-dir")
    parser.add_argument("--expansion-dir")
    parser.add_argument("--clear-active-dir")
    parser.add_argument("--outside-active-dir")
    parser.add_argument("--transfer-dir")
    parser.add_argument("--ungroup-dir")
    args = parser.parse_args()
    token = f"{time.time_ns()}-{os.getpid()}"
    paths = prepare_paths(
        (
            args.collapse_dir,
            args.expansion_dir,
            args.clear_active_dir,
            args.outside_active_dir,
            args.transfer_dir,
            args.ungroup_dir,
        ),
        ("collapse", "expansion", "clear-active", "outside-active", "transfer", "ungroup"),
        token,
    )
    sys.stdout.buffer.write(("\n".join(str(path) for path in paths) + "\n").encode("utf-8", errors="strict"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
