"""SDK-only authenticated package/alias closure; no processes or writes."""

from dataclasses import dataclass
import hashlib
import os
from pathlib import Path, PurePosixPath
import re
import stat

from . import msrv_files as F, msrv_git as G

PROOF = "kle-sdk-git-objects-v2"
ADMIN = "kle-sdk-git-admin-v2"
SOURCE = "kle-sdk-msrv-git-source-v2"


def shape(value, keys):
    if not isinstance(value, dict) or set(value) != set(keys.split()):
        raise ValueError("alias exact schema")


def hex_value(value, length):
    if not isinstance(value, str) or not re.fullmatch("[0-9a-f]{" + str(length) + "}", value):
        raise ValueError("alias lowercase hex required")
    return value


def identity(info):
    return {"device": info.st_dev, "inode": info.st_ino, "size": info.st_size,
            "mtime_ns": info.st_mtime_ns, "ctime_ns": info.st_ctime_ns, "mode": info.st_mode}


def identity_schema(value):
    shape(value, "device inode size mtime_ns ctime_ns mode")
    if any(type(n) is not int or n < 0 for n in value.values()):
        raise ValueError("alias strict identity integer")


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


def alias_schema(value):
    shape(value, "blob_oid raw_hex raw_sha256 identity target")
    hex_value(value["blob_oid"], 40)
    hex_value(value["raw_sha256"], 64)
    raw_hex = value["raw_hex"]
    if not isinstance(raw_hex, str) or not re.fullmatch(r"(?:[0-9a-f]{2})+", raw_hex):
        raise ValueError("alias raw hex")
    raw = bytes.fromhex(raw_hex)
    raw_parts(raw)
    if blob_oid(raw) != value["blob_oid"] or hashlib.sha256(raw).hexdigest() != value["raw_sha256"]:
        raise ValueError("alias raw/blob authentication")
    identity_schema(value["identity"])
    target = value["target"]
    shape(target, "relative kind mode oid identity")
    G.package_parts(target["relative"])
    if target["kind"] not in ("file", "tree") or target["mode"] not in (
            ("040000",) if target["kind"] == "tree" else ("100644", "100755")):
        raise ValueError("alias target kind/mode")
    hex_value(target["oid"], 40)
    identity_schema(target["identity"])
    return value


def trees_schema(value):
    if not isinstance(value, dict):
        raise ValueError("alias trees map")
    for relative, item in value.items():
        G.package_parts(relative)
        shape(item, "oid role")
        hex_value(item["oid"], 40)
        if item["role"] not in ("complete", "ancestor"):
            raise ValueError("alias tree role")


def _resolve_target(relative, raw, lookup):
    stack = list(relative.parent.parts) if relative.parent != PurePosixPath(".") else []
    parts = raw_parts(raw)
    for index, part in enumerate(parts):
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
        if index + 1 < len(parts) and mode != b"40000":
            raise ValueError("alias intermediate component is not tracked tree")
    return dest, mode, oid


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


def root_oid(record):
    shape(record, "revision package_path objects")
    first = G.object_bytes(record["revision"], record["objects"], "commit").split(b"\n", 1)[0]
    if not re.fullmatch(rb"tree [0-9a-f]{40}", first):
        raise ValueError("commit root tree missing")
    return first[5:].decode("ascii")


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


@dataclass(frozen=True)
class GitPackageProjection:
    source_files: dict
    descriptor: dict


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


def derive_scope(record, package_root, read_tree):
    """read_tree is the original bounded collector read, or authenticated saved trees."""
    from .msrv_git_collect import OBJECT_COUNT
    checkout = G.checkout_root(record, package_root)
    root = root_oid(record)
    needed = {record["revision"]}
    trees, aliases, complete, active = {}, {}, set(), set()
    expanded = 0

    def rows(relative, oid, role="ancestor"):
        needed.add(oid)
        value = parse_rows(read_tree(oid, "tree"))
        key = relative.as_posix()
        old = trees.get(key)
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
            F.safe(checkout / relative, directory=True)
            mode, oid = rows(relative, oid)[part.encode("utf-8")]
            relative /= part
        return relative, mode, oid

    def target(relative, raw):
        def live_lookup(stack):
            dest, mode, oid = lookup(stack)
            if mode == b"40000":
                F.safe(checkout / dest, directory=True)
            elif mode in (b"100644", b"100755"):
                F.safe(checkout / dest)
            return dest, mode, oid
        return _resolve_target(relative, raw, live_lookup)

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
        current = rows(relative, oid, "complete")
        for name, (mode, child) in current.items():
            path = relative / name.decode("utf-8")
            if mode == b"40000":
                walk(path, child, depth + 1)
            elif mode == b"120000":
                raw, link_identity = _read_alias(checkout, path, child)
                dest, target_mode, target_oid = target(path, raw)
                target_path = F.safe(checkout / dest, directory=target_mode == b"40000")
                item = {"blob_oid": child, "raw_hex": raw.hex(),
                        "raw_sha256": hashlib.sha256(raw).hexdigest(), "identity": link_identity,
                        "target": {"relative": dest.as_posix(),
                                   "kind": "tree" if target_mode == b"40000" else "file",
                                   "mode": "040000" if target_mode == b"40000" else target_mode.decode(),
                                   "oid": target_oid, "identity": identity(target_path.stat())}}
                aliases[path.as_posix()] = alias_schema(item)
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


def observe_scope(record, package_root, scope):
    read = lambda oid, kind: G.object_bytes(oid, record["objects"], kind)
    current = derive_scope(record, package_root, read)
    if current != scope or set(record["objects"]) != current.needed_objects:
        raise ValueError("exact alias scope/object domain changed")
    admin = admin_snapshot_v2(record, package_root)
    files = {}
    count = 0

    def regular(relative, mode, oid):
        file = F.safe(current.checkout_root / relative)
        before = identity(file.stat())
        raw = F.read(file)
        if blob_oid(raw) != oid or bool(before["mode"] & 0o111) != (mode == b"100755"):
            raise ValueError("pinned Git blob/source or executable mode mismatch")
        if identity(file.stat()) != before:
            raise ValueError("regular target changed during observation")
        F.merge(files, {str(file): hashlib.sha256(raw).hexdigest()})
        if len(files) > 100000:
            raise ValueError("Git package file cap")

    for relative in sorted(current.complete_roots):
        tree = current.ancestor_trees[relative]["oid"]
        expected = parse_rows(read(tree, "tree"))
        directory = F.safe(current.checkout_root / relative, directory=True)
        actual = set()
        ignored = set()
        if directory == current.checkout_root:
            ignored.add(b".git")
            marker = admin["marker"]
            if marker["present"] and not marker["tracked"]:
                ignored.add(b".cargo-ok")
        # listdirを内部利用するPath実装でも全件を先に確保しない。
        with os.scandir(directory) as entries:
            for entry in entries:
                name = os.fsencode(entry.name)
                if name in ignored:
                    continue
                count += 1
                if count > 100000:
                    raise ValueError("Git package file cap")
                if name not in expected or name in actual:
                    raise ValueError("pinned Git complete tree entries mismatch")
                actual.add(name)
        if actual != set(expected):
            raise ValueError("pinned Git complete tree entries mismatch")
        for name, (mode, oid) in expected.items():
            if mode in (b"100644", b"100755"):
                regular(PurePosixPath(relative) / name.decode("utf-8"), mode, oid)
    for item in current.aliases.values():
        target = item["target"]
        if target["kind"] == "file":
            regular(target["relative"], target["mode"].encode(), target["oid"])
        if identity((current.checkout_root / target["relative"]).stat()) != target["identity"]:
            raise ValueError("alias target identity changed")
    if str(package_root / "Cargo.toml") not in files:
        raise ValueError("complete package manifest missing")
    marker = admin["marker"]
    if marker["present"] and not marker["tracked"]:
        F.merge(files, {marker["path"]: marker["sha256"]})
    if derive_scope(record, package_root, read) != current:
        raise ValueError("alias changed between observations")
    return GitSourceObservation(files, current.aliases, current.ancestor_trees, admin)


def source_map_v2(frame, metadata, lock):
    from . import evidence as E
    packages = [p for p in metadata["packages"] if isinstance(p.get("source"), str)
                and p["source"].startswith("git+")]
    frame = F.safe(frame, directory=True)
    proof_path, admin_path = frame / "git-source-proof.json", frame / "git-source-admin.json"
    proof, admin = F.load(proof_path), F.load(admin_path)
    for value, schema in ((proof, PROOF), (admin, ADMIN)):
        shape(value, "schema packages")
        if (value["schema"] != schema or not isinstance(value["packages"], dict)
                or set(value["packages"]) != {p["id"] for p in packages}
                or len(packages) != len(value["packages"])):
            raise ValueError("complete v2 Git proof/admin schema/domain")
    result = F.inventory([proof_path, admin_path])
    for package in packages:
        E.package_id(package)
        source = package["source"]
        if not re.fullmatch(r"git\+[^#]+#[0-9a-f]{40}", source) or E.identity(package) not in lock:
            raise ValueError("Git source/lock revision mismatch")
        record = proof["packages"][package["id"]]
        shape(record, "revision package_path objects")
        if record["revision"] != source.rsplit("#", 1)[1]:
            raise ValueError("Git proof revision mismatch")
        root = F.safe(package["manifest_path"]).parent
        G.validate_objects(frame, record["objects"])
        snapshot = admin["packages"][package["id"]]
        shape(snapshot, "admin files aliases trees")
        trees_schema(snapshot["trees"])
        if not isinstance(snapshot["aliases"], dict):
            raise ValueError("alias map")
        for relative, alias in snapshot["aliases"].items():
            G.package_parts(relative)
            alias_schema(alias)
        scope = derive_scope(record, root, lambda oid, kind: G.object_bytes(oid, record["objects"], kind))
        observation = observe_scope(record, root, scope)
        if F.canonical(admin["packages"][package["id"]]) != F.canonical(observation.to_json()):
            raise ValueError("Git alias admin/source changed or unknown schema attributes")
        F.merge(result, observation.regular_files)
        F.merge(result, F.refs(record["objects"]))
    return result


def _projection(frame, package_id, package_root, frozen, metadata, lock, authenticated):
    packages = [p for p in metadata["packages"] if p["id"] == package_id]
    if len(packages) != 1 or F.safe(packages[0]["manifest_path"]).parent != package_root:
        raise ValueError("projection metadata/package root mismatch")
    if any(frozen.get(p) != digest for p, digest in authenticated.items()):
        raise ValueError("complete alias proof/source missing from parent freeze")
    def sealed_json(name):
        path = frame / name
        return F.receipt_json({"path": str(path), "sha256": authenticated[str(path)]})
    proof = sealed_json("git-source-proof.json")
    record = proof["packages"][package_id]
    snapshot = sealed_json("git-source-admin.json")["packages"][package_id]
    files = {p: item["sha256"] for p, item in snapshot["files"].items()}
    descriptor = {"schema": SOURCE, "root": str(package_root),
                  "manifest_path": packages[0]["manifest_path"], "targets": [], "checksum_file": None,
                  "source_seal_sha256": F.sha(frame / "msrv-source-seal.json"),
                  "files": {Path(p).relative_to(package_root).as_posix(): digest for p, digest in files.items()
                            if Path(p).is_relative_to(package_root)},
                  "checkout_root": snapshot["admin"]["checkout_root"], "revision": record["revision"],
                  "package_path": record["package_path"], "proof_sha256": authenticated[str(frame / "git-source-proof.json")],
                  "admin_sha256": authenticated[str(frame / "git-source-admin.json")]}
    return GitPackageProjection(files, descriptor)


def package_projection(frame, package_id, package_root, frozen):
    from . import acceptance as A, evidence as E, msrv_git_verify as V
    frame = F.safe(frame, directory=True)
    _, local = A.check_frame(frame)
    bound = A.binding(frame, local)
    metadata = F.load(frame / "metadata.json")
    lock = E.lock_packages(frame / "after.toml")
    authenticated = V.revalidate_alias_and_source_map(frame, metadata, lock)
    projection = _projection(frame, package_id, package_root, frozen, metadata, lock, authenticated)
    if projection.descriptor["source_seal_sha256"] != bound["source_seal_sha256"]:
        raise ValueError("projection source/frame binding changed")
    return projection
