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


def validate_objects(frame, objects):
    base = F.safe(frame / "git-object-proof", directory=True)
    if not isinstance(objects, dict) or not objects or len(objects) > 100000:
        raise ValueError("Git proof object count cap")
    total = 0
    for oid, descriptor in objects.items():
        if not re.fullmatch(r"[0-9a-f]{40}", oid):
            raise ValueError("invalid Git object identity")
        if not isinstance(descriptor, dict) or set(descriptor) != {"path", "sha256"}:
            raise ValueError("Git object descriptor schema")
        path = F.safe(descriptor["path"])
        if not path.is_relative_to(base):
            raise ValueError("Git object outside current frame")
        raw = F.receipt(descriptor)
        total += len(raw)
        if total > F.CAP:
            raise ValueError("Git proof aggregate byte cap")
        kind = raw.partition(b" ")[0]
        if kind not in (b"commit", b"tree"):
            raise ValueError("Git proof unsupported object type")
        object_bytes(oid, objects, kind.decode("ascii"))


def admin_snapshot(record, root):
    checkout = checkout_root(record, root)
    commit = object_bytes(record["revision"], record["objects"], "commit")
    first = commit.split(b"\n", 1)[0]
    if not re.fullmatch(rb"tree [0-9a-f]{40}", first):
        raise ValueError("commit root tree missing")
    tracked = b".cargo-ok" in tree_rows(first[5:].decode(), record["objects"])
    marker = checkout / ".cargo-ok"
    present = marker.exists() or marker.is_symlink()
    item = {"path": str(marker), "tracked": tracked, "present": present,
            "classification": "tracked" if tracked else "cargo-checkout-admin",
            "sha256": None, "size": None, "mode": None}
    if present and not tracked:
        F.safe(marker)
        info = marker.stat()
        if info.st_size != 0 or info.st_mode & 0o111:
            raise ValueError("invalid checkout root .cargo-ok")
        item.update(sha256=F.sha(marker), size=0, mode=stat.S_IMODE(info.st_mode))
    return {"checkout_root": str(checkout), "marker": item}


def package_tree(record, root, admin=None):
    objects = record["objects"]
    commit = object_bytes(record["revision"], objects, "commit")
    first = commit.split(b"\n", 1)[0]
    if not re.fullmatch(rb"tree [0-9a-f]{40}", first):
        raise ValueError("commit root tree missing")
    oid = first[5:].decode("ascii")
    relative = record["package_path"]
    for part in package_parts(relative):
        mode, oid = tree_rows(oid, objects)[part.encode("utf-8")]
        if mode != b"40000":
            raise ValueError("Git package ancestor not tree")
    expected = {}
    work = [(oid, Path("."), 0)]
    visited = 0
    while work:
        visited += 1
        if visited > 100000:
            raise ValueError("Git expanded tree count cap")
        tree, prefix, depth = work.pop()
        if depth > 128:
            raise ValueError("Git tree depth cap")
        for name, (mode, child) in tree_rows(tree, objects).items():
            path = prefix / name.decode("utf-8")
            if mode == b"40000":
                work.append((child, path, depth + 1))
            else:
                file = F.safe(root / path)
                data = F.read(file)
                blob = b"blob " + str(len(data)).encode() + b"\0" + data
                if hashlib.sha1(blob).hexdigest() != child:
                    raise ValueError("pinned Git blob/source mismatch")
                if bool(file.stat().st_mode & 0o111) != (mode == b"100755"):
                    raise ValueError("pinned Git executable mode mismatch")
                expected[str(file)] = F.sha(file)
            if len(expected) + len(work) > 100000:
                raise ValueError("Git package file cap")
    actual = F.inventory(F.tree_files(root, exclude_git=True))
    if admin is not None:
        marker = admin["marker"]
        if marker["present"] and not marker["tracked"]:
            if Path(marker["path"]).parent == root:
                actual.pop(marker["path"], None)
    if actual != expected or str(root / "Cargo.toml") not in expected:
        raise ValueError("pinned Git complete package tree mismatch")
    if admin is not None:
        marker = admin["marker"]
        if marker["present"] and not marker["tracked"]:
            expected[marker["path"]] = marker["sha256"]
    return expected


def source_details(files, admin):
    return {path: {"sha256": digest, "size": F.safe(path).stat().st_size,
                   "mode": stat.S_IMODE(F.safe(path).stat().st_mode),
                   "classification": ("cargo-checkout-admin" if path == admin["marker"]["path"]
                                      and not admin["marker"]["tracked"] else "tracked")}
            for path, digest in files.items()}


def source_map(frame, metadata, lock):
    from . import evidence as E
    packages = [p for p in metadata["packages"] if isinstance(p.get("source"), str)
                and p["source"].startswith("git+")]
    if not packages:
        return {}
    frame = F.safe(frame, directory=True)
    proof_path = frame / "git-source-proof.json"
    proof = F.load(proof_path)
    if (set(proof) != {"schema", "packages"} or proof.get("schema") != "kle-sdk-git-objects-v1"
            or set(proof["packages"]) != {p["id"] for p in packages}):
        raise ValueError("complete independent pinned Git proof pending")
    admin_path = frame / "git-source-admin.json"
    admin_proof = F.load(admin_path)
    if (set(admin_proof) != {"schema", "packages"}
            or admin_proof["schema"] != "kle-sdk-git-admin-v1"
            or set(admin_proof["packages"]) != set(proof["packages"])):
        raise ValueError("Git admin seal schema")
    result = F.inventory([proof_path, admin_path])
    for package in packages:
        E.package_id(package)
        source = package["source"]
        if not re.fullmatch(r"git\+[^#]+#[0-9a-f]{40}", source) or E.identity(package) not in lock:
            raise ValueError("Git source/lock revision mismatch")
        record = proof["packages"][package["id"]]
        if set(record) != {"revision", "package_path", "objects"} or record["revision"] != source.rsplit("#", 1)[1]:
            raise ValueError("Git proof revision mismatch")
        root = F.safe(Path(package["manifest_path"])).parent
        validate_objects(frame, record["objects"])
        admin = admin_snapshot(record, root)
        files = package_tree(record, root, admin)
        snapshot = {"admin": admin, "files": source_details(files, admin)}
        if F.canonical(admin_proof["packages"][package["id"]]) != F.canonical(snapshot):
            raise ValueError("Git admin/source seal changed or unknown schema attributes")
        F.merge(result, files)
        F.merge(result, F.refs(record["objects"]))
    return result
