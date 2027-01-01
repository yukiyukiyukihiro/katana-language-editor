"""Pure pinned Git-object/package-tree authentication; no Git CLI or network."""

import hashlib
from pathlib import Path, PurePosixPath
import re
import stat

from . import msrv_files as F


def object_bytes(oid, objects, kind):
    if not isinstance(oid, str) or not re.fullmatch(r"[0-9a-f]{40}", oid):
        raise ValueError("invalid pinned Git object identity")
    raw = F.receipt(objects[oid])
    if hashlib.sha1(raw).hexdigest() != oid:
        raise ValueError("pinned Git object SHA mismatch")
    header, separator, payload = raw.partition(b"\0")
    if not separator or header != kind.encode() + b" " + str(len(payload)).encode():
        raise ValueError("Git object type/size mismatch")
    return payload


def tree_rows(oid, objects):
    raw = object_bytes(oid, objects, "tree")
    return parse_rows(raw)


def parse_rows(raw):
    rows = {}
    while raw:
        entry, separator, rest = raw.partition(b"\0")
        if not separator or len(rest) < 20:
            raise ValueError("truncated pinned Git tree")
        mode, separator, name = entry.partition(b" ")
        if (not separator or mode not in (b"40000", b"100644", b"100755")
                or not name or name in (b".", b"..", b".git") or b"/" in name or name in rows):
            raise ValueError("unsupported/duplicate Git tree entry")
        rows[name] = (mode, rest[:20].hex())
        raw = rest[20:]
        if len(rows) > 100000:
            raise ValueError("Git tree count cap")
    return rows


def package_parts(relative):
    if (not isinstance(relative, str) or relative.startswith("/")
            or ".." in PurePosixPath(relative).parts
            or str(PurePosixPath(relative)) != relative):
        raise ValueError("unsafe Git package path")
    parts = () if relative == "." else PurePosixPath(relative).parts
    if len(parts) > 128:
        raise ValueError("Git ancestor depth cap")
    return parts


def checkout_root(record, root):
    checkout = root
    for part in reversed(package_parts(record["package_path"])):
        if checkout.name != part:
            raise ValueError("metadata/package path mismatch")
        checkout = checkout.parent
    F.safe(checkout, directory=True)
    if (checkout.parent.parent.name != "checkouts"
            or checkout.parent.parent.parent.name != "git"
            or not re.fullmatch(r"[0-9a-f]{7,40}", checkout.name)
            or not record["revision"].startswith(checkout.name)):
        raise ValueError("metadata Cargo checkout root binding pending")
    return checkout
