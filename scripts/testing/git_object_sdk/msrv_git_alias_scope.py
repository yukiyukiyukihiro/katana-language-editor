"""Alias tree traversal and live checkout observation."""

from dataclasses import dataclass
import hashlib
import os
from pathlib import Path, PurePosixPath
import stat

from . import msrv_files as F, msrv_git as G


def shape(value, keys):
    if not isinstance(value, dict) or set(value) != set(keys.split()):
        raise ValueError("alias exact schema")


def parse_rows(raw):
    rows = {}
    while raw:
        entry, separator, rest = raw.partition(b"\0")
        if not separator or len(rest) < 20:
            raise ValueError("truncated alias Git tree")
        mode, separator, name = entry.partition(b" ")
        if (not separator or mode not in (b"40000", b"100644", b"100755", b"120000")
                or not name or name in (b".", b"..", b".git") or b"/" in name or name in rows
                or len(Path(name.decode("utf-8")).parts) != 1):
            raise ValueError("unsupported/duplicate alias Git tree entry")
        rows[name] = (mode, rest[:20].hex())
        raw = rest[20:]
        if len(rows) > 100000:
            raise ValueError("Git tree count cap")
    return rows


@dataclass(frozen=True)
class GitAliasScope:
    checkout_root: Path
    revision: str
    package_path: str
    needed_objects: frozenset
    complete_roots: frozenset
    ancestor_trees: dict
    aliases: dict


@dataclass(frozen=True)
class GitSourceObservation:
    regular_files: dict
    aliases: dict
    trees: dict
    admin: dict

    def to_json(self):
        return {"admin": self.admin, "files": G.source_details(self.regular_files, self.admin),
                "aliases": self.aliases, "trees": self.trees}


def root_oid(record):
    shape(record, "revision package_path objects")
    first = G.object_bytes(record["revision"], record["objects"], "commit").split(b"\n", 1)[0]
    if not __import__("re").fullmatch(rb"tree [0-9a-f]{40}", first):
        raise ValueError("commit root tree missing")
    return first[5:].decode("ascii")


def _read_alias(checkout, relative, oid):
    file = checkout / relative
    F.safe(file.parent, directory=True)
    before = file.lstat()
    if not stat.S_ISLNK(before.st_mode) or before.st_size > F.CAP:
        raise ValueError("tracked alias is not a bounded live link")
    raw = os.fsencode(os.readlink(file))
    after = file.lstat()
    if identity(before) != identity(after) or len(raw) > F.CAP or blob_oid(raw) != oid:
        raise ValueError("alias live identity/raw Git blob mismatch")
    raw_parts(raw)
    return raw, identity(before)


def identity(info):
    return {"device": info.st_dev, "inode": info.st_ino, "size": info.st_size,
            "mtime_ns": info.st_mtime_ns, "ctime_ns": info.st_ctime_ns, "mode": info.st_mode}


def blob_oid(raw):
    return hashlib.sha1(b"blob " + str(len(raw)).encode() + b"\0" + raw).hexdigest()


def raw_parts(raw):
    text = raw.decode("utf-8", errors="strict")
    parts = text.split("/")
    if (not text or b"\0" in raw or PurePosixPath(text).is_absolute()
            or Path(text).is_absolute() or any(p in ("", ".", ".git") for p in parts)
            or any(len(Path(p).parts) != 1 for p in parts if p != "..")):
        raise ValueError("unsafe alias raw target")
    if len(parts) > 128:
        raise ValueError("alias component depth cap")
    return parts


def _resolve_target(relative, raw, lookup):
    stack = list(relative.parent.parts) if relative.parent != PurePosixPath(".") else []
    for index, part in enumerate(raw_parts(raw)):
        if part == "..":
            if not stack:
                raise ValueError("alias escaped checkout")
            stack.pop()
        else:
            stack.append(part)
        if len(stack) > 128:
            raise ValueError("alias resolved depth cap")
        dest, mode, oid = lookup(stack)
        if mode not in (b"40000", b"100644", b"100755"):
            raise ValueError("alias target chain/special not admitted")
        if index + 1 < len(raw_parts(raw)) and mode != b"40000":
            raise ValueError("alias intermediate component is not tracked tree")
    return dest, mode, oid


def derive_scope(record, package_root, read_tree):
    from .msrv_git_collect import OBJECT_COUNT
    checkout, root = G.checkout_root(record, package_root), root_oid(record)
    needed, trees, aliases, complete, active = {record["revision"]}, {}, {}, set(), set()
    expanded = 0

    def rows(relative, oid, role="ancestor"):
        needed.add(oid)
        value = parse_rows(read_tree(oid, "tree"))
        key, old = relative.as_posix(), trees.get(relative.as_posix())
        if old and old["oid"] != oid:
            raise ValueError("alias tree identity disagreement")
        trees[key] = {"oid": oid, "role": "complete" if role == "complete" or
                      (old and old["role"] == "complete") else "ancestor"}
        return value

    def lookup(parts):
        relative, mode, oid = PurePosixPath("."), b"40000", root
        F.safe(checkout, directory=True)
        for part in parts:
            if mode != b"40000":
                raise ValueError("alias forward component is not tracked tree")
            mode, oid = rows(relative, oid)[part.encode("utf-8")]
            relative /= part
        return relative, mode, oid

    def walk(relative, oid, depth):
        nonlocal expanded
        key = relative.as_posix()
        if key in active:
            raise ValueError("alias target tree cycle")
        if key in complete:
            return
        expanded += 1
        if depth > 128 or expanded > OBJECT_COUNT:
            raise ValueError("complete object traversal cap")
        F.safe(checkout / relative, directory=True)
        active.add(key)
        for name, (mode, child) in rows(relative, oid, "complete").items():
            path = relative / name.decode("utf-8")
            if mode == b"40000":
                walk(path, child, depth + 1)
            elif mode == b"120000":
                raw, link_identity = _read_alias(checkout, path, child)
                dest, target_mode, target_oid = _resolve_target(path, raw, lookup)
                target_path = F.safe(checkout / dest, directory=target_mode == b"40000")
                aliases[path.as_posix()] = {"blob_oid": child, "raw_hex": raw.hex(),
                    "raw_sha256": hashlib.sha256(raw).hexdigest(), "identity": link_identity,
                    "target": {"relative": dest.as_posix(), "kind": "tree" if target_mode == b"40000" else "file",
                               "mode": "040000" if target_mode == b"40000" else target_mode.decode(),
                               "oid": target_oid, "identity": identity(target_path.stat())}}
                if target_mode == b"40000":
                    walk(dest, target_oid, depth + 1)
            if len(aliases) > 100000:
                raise ValueError("Git package file cap")
        active.remove(key)
        complete.add(key)

    package, mode, oid = lookup(G.package_parts(record["package_path"]))
    if mode != b"40000":
        raise ValueError("package ancestor not tree")
    walk(package, oid, 0)
    return GitAliasScope(checkout, record["revision"], record["package_path"],
                         frozenset(needed), frozenset(complete), trees, aliases)


def admin_snapshot_v2(record, root):
    checkout = G.checkout_root(record, root)
    tracked = b".cargo-ok" in parse_rows(G.object_bytes(root_oid(record), record["objects"], "tree"))
    marker = checkout / ".cargo-ok"
    present = marker.exists() or marker.is_symlink()
    item = {"path": str(marker), "tracked": tracked, "present": present,
            "classification": "tracked" if tracked else "cargo-checkout-admin",
            "sha256": None, "size": None, "mode": None}
    if present and not tracked:
        info = F.safe(marker).stat()
        if info.st_size != 0 or info.st_mode & 0o111:
            raise ValueError("invalid checkout root .cargo-ok")
        item.update(sha256=F.sha(marker), size=0, mode=stat.S_IMODE(info.st_mode))
    return {"checkout_root": str(checkout), "marker": item}
