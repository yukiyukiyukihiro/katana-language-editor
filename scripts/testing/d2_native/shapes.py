"""Exact scalar and source-manifest schemas."""

from pathlib import PurePosixPath
import re

from .contract import require


def text(value):
    require(type(value) is str and value and not any(ord(c) < 32 for c in value), "invalid string")
    return value


def sha(value, width=40):
    require(type(value) is str and re.fullmatch(r"[a-f0-9]{" + str(width) + "}", value), "invalid SHA")
    return value


def boolean(value):
    require(type(value) is bool, "expected boolean")
    return value


def source_manifest(value):
    require(type(value) is dict and value, "missing source manifest")
    for path, digest in value.items():
        text(path)
        rel = PurePosixPath(path)
        require(not rel.is_absolute() and ".." not in rel.parts and rel.as_posix() == path
                and "\\" not in path, "unsafe source path")
        sha(digest, 64)
    return value
