"""Bounded raw observation helpers; no acceptance decisions."""

import hashlib
import json
import math
import os
from pathlib import Path
import stat
import subprocess
import time

RAW_CAP = 128 * 1024 * 1024
JSON_CAP = 16 * 1024 * 1024
FILE_COUNT_CAP = 100000


def _raise_walk_error(error):
    raise error


def safe_path(value, directory=False):
    path = Path(value)
    if (isinstance(value, str) and value != str(path) or
            not path.is_absolute() or str(path) != str(path.resolve())):
        raise ValueError("noncanonical absolute path")
    if any(item.is_symlink() for item in (path, *path.parents)):
        raise ValueError("symlink path")
    mode = path.stat().st_mode
    if not (stat.S_ISDIR(mode) if directory else stat.S_ISREG(mode)):
        raise ValueError("not a regular input")
    return path


def sha(path):
    checksum = hashlib.sha256()
    with safe_path(path).open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            checksum.update(block)
    return checksum.hexdigest()


def descriptor(path, cap=RAW_CAP):
    path = safe_path(path)
    size = path.stat().st_size
    result = {"path": str(path), "sha256": sha(path)}
    if size > cap:
        raise ValueError("post-capture byte cap exceeded")
    return result


def _pairs(items):
    result = {}
    for key, value in items:
        if key in result:
            raise ValueError("duplicate JSON key")
        result[key] = value
    return result


def _constant(value):
    raise ValueError("nonfinite JSON number")


def _float(value):
    number = float(value)
    if not math.isfinite(number):
        raise ValueError("nonfinite JSON number")
    return number


def loads(value):
    if len(value) > JSON_CAP:
        raise ValueError("JSON byte cap exceeded")
    if isinstance(value, bytes):
        value = value.decode("utf-8", errors="strict")
    if len(value.encode("utf-8")) > JSON_CAP:
        raise ValueError("JSON byte cap exceeded")
    return json.loads(value, object_pairs_hook=_pairs, parse_constant=_constant, parse_float=_float)


def canonical_sha(value):
    raw = json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()
    return hashlib.sha256(raw).hexdigest()


def exclusive_json(path, value):
    raw = json.dumps(value, sort_keys=True, indent=2, allow_nan=False).encode() + b"\n"
    if len(raw) > RAW_CAP:
        raise ValueError("receipt byte cap exceeded")
    with _exclusive(path) as stream:
        stream.write(raw)


def _exclusive(path):
    path = Path(path)
    safe_path(path.parent, directory=True)
    flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW
    return os.fdopen(os.open(path, flags, 0o600), "wb")


def tree_files(root):
    root = safe_path(root, directory=True)
    result = {}
    for directory, directories, files in os.walk(root, followlinks=False, onerror=_raise_walk_error):
        for name in directories:
            safe_path(Path(directory) / name, directory=True)
        for name in files:
            path = safe_path(Path(directory) / name)
            result[str(path)] = sha(path)
            if len(result) > FILE_COUNT_CAP:
                raise ValueError("file inventory count cap exceeded")
    return result
