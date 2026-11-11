"""Private immutable snapshot of an actually admitted collection launch."""

from dataclasses import dataclass
from pathlib import Path
import sys

from .collection_admission import admission, manifest, require_hook
from .collection_contract import SENTINEL, cache_prefix, load_context
from .common import InventoryError, digest, packed


@dataclass(frozen=True, init=False, slots=True)
class _Prepared:
    path: Path
    context_bytes: bytes
    sources: tuple[tuple[str, str], ...]
    command: tuple[str, ...]


def _prepare(path):
    path = Path(path)
    raw = path.read_bytes()
    context = load_context(path)
    root = Path(context["root"])
    before = admission(root)
    if digest(packed(before)) != context["source_digest"]:
        raise InventoryError("source/context differs before child launch")
    if context["mode"] == "main_only":
        require_hook(root, context["script"])
    bootstrap = root / "scripts/testing/runner_platform/collection_bootstrap.py"
    prefix = cache_prefix(path)
    command = (sys.executable, "-I", "-S", "-B", "-X", "pycache_prefix=" + str(prefix),
               str(bootstrap), SENTINEL + str(path))
    if path.read_bytes() != raw or manifest(root) != before:
        raise InventoryError("source/context changed during preparation")
    prepared = object.__new__(_Prepared)
    object.__setattr__(prepared, "path", path)
    object.__setattr__(prepared, "context_bytes", raw)
    object.__setattr__(prepared, "sources", tuple((item["path"], item["sha256"]) for item in before))
    object.__setattr__(prepared, "command", command)
    return prepared


def _revalidate(prepared):
    if type(prepared) is not _Prepared:
        raise InventoryError("invalid prepared collection")
    context = load_context(prepared.path)
    if prepared.path.read_bytes() != prepared.context_bytes:
        raise InventoryError("prepared context bytes changed")
    before = [dict(path=path, sha256=sha256) for path, sha256 in prepared.sources]
    if manifest(Path(context["root"])) != before:
        raise InventoryError("prepared source set/hash changed")
    prefix = cache_prefix(prepared.path)
    command = (sys.executable, "-I", "-S", "-B", "-X", "pycache_prefix=" + str(prefix),
               str(Path(context["root"]) / "scripts/testing/runner_platform/collection_bootstrap.py"),
               SENTINEL + str(prepared.path))
    if command != prepared.command:
        raise InventoryError("prepared command changed")
    return context, before
