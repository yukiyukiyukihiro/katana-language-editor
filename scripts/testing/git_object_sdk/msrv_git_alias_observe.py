"""Live alias target and regular-file observation."""

import hashlib
import os
from pathlib import PurePosixPath

from . import msrv_files as F, msrv_git as G
from .msrv_git_alias_scope import admin_snapshot_v2, blob_oid, derive_scope, parse_rows, GitSourceObservation


def observe_scope(record, package_root, scope, *, scan=None):
    scan = scan or os.scandir
    read = lambda oid, kind: G.object_bytes(oid, record["objects"], kind)
    current = derive_scope(record, package_root, read)
    if current != scope or set(record["objects"]) != current.needed_objects:
        raise ValueError("exact alias scope/object domain changed")
    admin, files = admin_snapshot_v2(record, package_root), {}
    for relative in sorted(current.complete_roots):
        expected = parse_rows(read(current.ancestor_trees[relative]["oid"], "tree"))
        directory = F.safe(current.checkout_root / relative, directory=True)
        ignored = {b".git"}
        if relative == PurePosixPath(".") and admin["marker"]["present"] and not admin["marker"]["tracked"]:
            ignored.add(b".cargo-ok")
        actual = set()
        with scan(directory) as entries:
            for entry in entries:
                name = os.fsencode(entry.name)
                if name in ignored:
                    continue
                if name not in expected or name in actual:
                    raise ValueError("pinned Git complete tree entries mismatch")
                actual.add(name)
        if actual != set(expected):
            raise ValueError("pinned Git complete tree entries mismatch")
        for name, (mode, oid) in expected.items():
            if mode in (b"100644", b"100755"):
                file = F.safe(current.checkout_root / relative / name.decode("utf-8"))
                raw = F.read(file)
                if blob_oid(raw) != oid or bool(file.stat().st_mode & 0o111) != (mode == b"100755"):
                    raise ValueError("pinned Git blob/source or executable mode mismatch")
                files[str(file)] = hashlib.sha256(raw).hexdigest()
    for item in current.aliases.values():
        target = item["target"]
        if target["kind"] == "file":
            file = F.safe(current.checkout_root / target["relative"])
            raw = F.read(file)
            if blob_oid(raw) != target["oid"]:
                raise ValueError("pinned Git blob/source or executable mode mismatch")
            if {"device": file.stat().st_dev, "inode": file.stat().st_ino, "size": file.stat().st_size,
               "mtime_ns": file.stat().st_mtime_ns, "ctime_ns": file.stat().st_ctime_ns,
               "mode": file.stat().st_mode} != target["identity"]:
                raise ValueError("alias target identity changed")
            files[str(file)] = hashlib.sha256(raw).hexdigest()
    if str(package_root / "Cargo.toml") not in files:
        raise ValueError("complete package manifest missing")
    marker = admin["marker"]
    if marker["present"] and not marker["tracked"]:
        files[marker["path"]] = marker["sha256"]
    return GitSourceObservation(files, current.aliases, current.ancestor_trees, admin)
