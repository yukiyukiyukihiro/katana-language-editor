"""Finite, strict file evidence for the fixed acceptance entry."""

import hashlib
import json
import os
from pathlib import Path
import re
import stat

CAP = 128 * 1024 * 1024


def safe(value, directory=False):
    path = Path(value)
    if not path.is_absolute() or str(value) != str(path) or ".." in path.parts:
        raise ValueError("noncanonical absolute evidence path")
    for part in (path, *path.parents):
        if part.is_symlink():
            raise ValueError("symlink evidence path")
    mode = path.stat().st_mode
    if not (stat.S_ISDIR(mode) if directory else stat.S_ISREG(mode)):
        raise ValueError("not regular evidence")
    return path


def read(path):
    path = safe(path)
    if path.stat().st_size > CAP:
        raise ValueError("evidence byte cap")
    with path.open("rb") as stream:
        value = stream.read(CAP + 1)
    if len(value) > CAP:
        raise ValueError("growing evidence byte cap")
    return value


def sha(path):
    return hashlib.sha256(read(path)).hexdigest()


def pairs(items):
    value = {}
    for key, item in items:
        if key in value:
            raise ValueError("duplicate JSON key")
        value[key] = item
    return value


def invalid(value):
    raise ValueError("nonfinite JSON")


def decode(raw):
    return json.loads(raw, object_pairs_hook=pairs, parse_constant=invalid)
