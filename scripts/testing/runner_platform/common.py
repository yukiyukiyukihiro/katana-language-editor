"""Shared diagnostic-only data helpers."""

import hashlib
import json
import re
from functools import lru_cache
from pathlib import Path, PurePosixPath

VERSION = 1
PATH_SYNTAX_CACHE_MAXSIZE = 2048
PATH_SYNTAX_CACHE_MAX_CHARS = 1024
OS = {"linux", "macos", "windows"}
ALIASES = {
    "scripts/testing/test_workspace_content_oracle_controller_bootstrap.py": ("BootstrapProbes", "LocalBootstrapProbes"),
    "scripts/testing/test_workspace_content_oracle_controller_forced_bootstrap.py": ("ForcedBootstrapProbes", "LocalForcedBootstrap"),
    "scripts/testing/test_workspace_content_oracle_controller_ipc.py": ("ControllerIPC", "LocalControllerIPC"),
    "scripts/testing/test_workspace_content_oracle_controller_registered_bootstrap.py": ("RegisteredProbes", "LocalRegisteredProbes"),
    "scripts/testing/test_workspace_content_oracle_producer_io.py": ("ProducerIO", "LocalProducerIO"),
}


class InventoryError(ValueError):
    """Invalid source tree or policy contract."""


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def packed(value: object) -> bytes:
    return json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()


def read_json(path: Path) -> object:
    return read_json_snapshot(path)[1]


def read_json_snapshot(path: Path) -> tuple[bytes, object]:
    def pairs(items):
        result = {}
        for key, value in items:
            if key in result:
                raise InventoryError(f"duplicate JSON key: {key}")
            result[key] = value
        return result

    try:
        raw = path.read_bytes()
        value = json.loads(raw.decode("utf-8"), object_pairs_hook=pairs,
                           parse_constant=lambda number: reject(f"non-JSON number: {number}"))
        return raw, value
    except (OSError, UnicodeError, json.JSONDecodeError) as exc:
        raise InventoryError(f"invalid JSON {path}: {exc}") from exc


def reject(message):
    raise InventoryError(message)


def safe_path(value: str) -> bool:
    if type(value) is str and len(value) <= PATH_SYNTAX_CACHE_MAX_CHARS:
        return _safe_path_cached(value)
    return _safe_path_uncached(value)


@lru_cache(maxsize=PATH_SYNTAX_CACHE_MAXSIZE)
def _safe_path_cached(value: str) -> bool:
    return _safe_path_uncached(value)


def _safe_path_uncached(value: str) -> bool:
    path = PurePosixPath(value)
    return (bool(value) and "\\" not in value and ":" not in value
            and not any(ord(c) < 32 or ord(c) == 127 for c in value)
            and not path.is_absolute() and path.as_posix() == value
            and all(part not in {"", ".", ".."} for part in path.parts))


def valid_id(value: str) -> bool:
    if not isinstance(value, str) or value.count("::") != 1:
        return False
    source, definition = value.split("::")
    return (safe_path(source) and source.startswith("scripts/testing/")
            and source.endswith(".py") and bool(re.fullmatch(
                r"[A-Za-z_][A-Za-z0-9_]*\.test_[A-Za-z0-9_]+", definition)))
