"""Typed collection diagnostics and exclusive, checkout-local paths."""

import os
import re
import sys
from pathlib import Path
from typing import Literal, TypedDict

from .common import InventoryError, read_json
from .schema import validate_schema
from .sources import checked

ADMISSION = "scripts/testing/runner_platform/collection-admission.json"
POLICY = "scripts/testing/runner_platform/policy.json"
SENTINEL = "--kle-collect-only="
GLOBAL_SECONDS = 600
CHILD_SECONDS = 30


class CollectionRecord(TypedDict):
    schema_version: int
    kind: Literal["collection"]
    collection_only: Literal[True]
    cross_os_complete: Literal[False]
    host_os: str
    python: str
    inventory_digest: str
    policy_digest: str
    plan_digest: str
    source_before: str
    source_after: str
    candidates: list[dict[str, object]]
    collected_source_ids: list[str]
    foreign_assignments: list[list[str]]
    children: list[dict[str, object]]


def host_os():
    systems = {"darwin": "macos", "linux": "linux", "win32": "windows"}
    if sys.platform not in systems:
        raise InventoryError(f"unsupported actual OS: {sys.platform}")
    return systems[sys.platform]


def canonical_root(root):
    root = Path(root)
    if not root.is_absolute() or root != root.resolve(strict=True):
        raise InventoryError("collection requires a canonical absolute root")
    current = Path(root.anchor)
    for part in root.parts[1:]:
        current /= part
        if current.is_symlink():
            raise InventoryError("symlink in checkout root")
    return root


def output_path(root, output):
    output = Path(output)
    prefix = root / "tmp/acceptance"
    if not output.is_absolute() or not output.is_relative_to(prefix) or output == prefix:
        raise InventoryError("output must be a dedicated tmp/acceptance directory")
    ignored = checked(root, root / ".gitignore").read_text(encoding="utf-8").splitlines()
    if not ignores_tmp(ignored):
        raise InventoryError("tmp ignore rule is not unambiguous")
    checked(root, output)
    return output


def ignores_tmp(lines):
    """Prove root tmp stays excluded; deliberately not a general gitignore parser."""
    if not any(line in {"tmp", "/tmp", "tmp/", "/tmp/"} for line in lines):
        return False
    for line in lines:
        if not line.startswith("!"):
            continue
        pattern = line[1:].rstrip(" ").removeprefix("/")
        first = pattern.split("/", 1)[0]
        # 別のliteral root配下、またはtmp以外のbasenameは、除外済みroot tmpを再包含しない。
        if (not re.fullmatch(r"[A-Za-z0-9_.-]+", first) or first in {".", ".."}
                or first.casefold() == "tmp" or "\\" in pattern or "//" in pattern
                or any(part in {".", ".."} for part in pattern.split("/"))):
            return False
    return True


def cache_prefix(context_path):
    path = Path(context_path)
    if not path.is_absolute() or path.parent != path.parent.resolve(strict=True):
        raise InventoryError("noncanonical collection cache parent")
    prefix = path.parent / "pycache-prefix"
    if prefix.exists() or prefix.is_symlink():
        raise InventoryError("collection cache prefix must remain uncreated and nonsymlink")
    return prefix


def load_context(path):
    path = Path(path)
    context = read_json(path)
    validate_schema(context, "collection_context")
    root = canonical_root(context["root"])
    if not path.is_absolute() or path != path.resolve(strict=True):
        raise InventoryError("noncanonical context file")
    checked(root, path)
    output = output_path(root, context["output"])
    if path != output.parent / "context.json" or output.name != "observation.json":
        raise InventoryError("context/output binding differs")
    if output.exists() or output.is_symlink():
        raise InventoryError("observation output already exists")
    if context["host_os"] != host_os() or context["python"] != sys.version:
        raise InventoryError("context actual OS/Python mismatch")
    if context["mode"] == "main_only":
        checked(root, root / context["script"])
    elif context["script"] != "":
        raise InventoryError("discovery context cannot select a script")
    return context


def exclusive_json(path, document):
    from .common import packed
    with Path(path).open("xb") as stream:
        stream.write(packed(document) + b"\n")
        stream.flush()
        os.fsync(stream.fileno())
