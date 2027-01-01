"""SDK-only authenticated package/alias closure; no processes or writes."""

import hashlib
import os
from pathlib import Path
import re

from . import msrv_files as F, msrv_git as G
from .msrv_git_alias_scope import (_resolve_target, admin_snapshot_v2, blob_oid, derive_scope,
                                   parse_rows, raw_parts, root_oid)
from .msrv_git_alias_observe import observe_scope as _observe_scope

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


class GitPackageProjection:
    def __init__(self, source_files, descriptor):
        self.source_files, self.descriptor = source_files, descriptor


def observe_scope(record, package_root, scope):
    return _observe_scope(record, package_root, scope, scan=os.scandir)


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
                or set(value["packages"]) != {p["id"] for p in packages}):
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
        for relative, alias in snapshot["aliases"].items():
            G.package_parts(relative)
            alias_schema(alias)
        scope = derive_scope(record, root, lambda oid, kind: G.object_bytes(oid, record["objects"], kind))
        observation = observe_scope(record, root, scope)
        if F.canonical(snapshot) != F.canonical(observation.to_json()):
            raise ValueError("Git alias admin/source changed or unknown schema attributes")
        F.merge(result, observation.regular_files)
        F.merge(result, F.refs(record["objects"]))
    return result


def package_projection(frame, package_id, package_root, frozen):
    from . import acceptance as A, evidence as E, msrv_git_verify as V
    frame = F.safe(frame, directory=True)
    _, local = A.check_frame(frame)
    bound = A.binding(frame, local)
    metadata = F.load(frame / "metadata.json")
    lock = E.lock_packages(frame / "after.toml")
    authenticated = V.revalidate_alias_and_source_map(frame, metadata, lock)
    packages = [p for p in metadata["packages"] if p["id"] == package_id]
    if len(packages) != 1 or F.safe(packages[0]["manifest_path"]).parent != package_root:
        raise ValueError("projection metadata/package root mismatch")
    if any(frozen.get(p) != digest for p, digest in authenticated.items()):
        raise ValueError("complete alias proof/source missing from parent freeze")
    proof = F.receipt_json({"path": str(frame / "git-source-proof.json"),
                            "sha256": authenticated[str(frame / "git-source-proof.json")]})
    snapshot = F.receipt_json({"path": str(frame / "git-source-admin.json"),
                               "sha256": authenticated[str(frame / "git-source-admin.json")]})["packages"][package_id]
    record = proof["packages"][package_id]
    files = {p: item["sha256"] for p, item in snapshot["files"].items()}
    descriptor = {"schema": SOURCE, "root": str(package_root), "manifest_path": packages[0]["manifest_path"],
                  "targets": [], "checksum_file": None, "source_seal_sha256": F.sha(frame / "msrv-source-seal.json"),
                  "files": {Path(p).relative_to(package_root).as_posix(): digest for p, digest in files.items()
                            if Path(p).is_relative_to(package_root)}, "checkout_root": snapshot["admin"]["checkout_root"],
                  "revision": record["revision"], "package_path": record["package_path"],
                  "proof_sha256": authenticated[str(frame / "git-source-proof.json")],
                  "admin_sha256": authenticated[str(frame / "git-source-admin.json")]}
    if descriptor["source_seal_sha256"] != bound["source_seal_sha256"]:
        raise ValueError("projection source/frame binding changed")
    return GitPackageProjection(files, descriptor)
