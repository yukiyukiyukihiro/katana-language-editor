"""Bounded Git object collection orchestration."""

import hashlib
from pathlib import Path
import re
import time

from . import msrv_files as F, msrv_git as G


def collect(frame, metadata, lock, deadline_ns, binary, expected_hash, *, alias=False):
    from . import evidence as E, msrv_git_collect as C
    frame = F.safe(frame, directory=True)
    try:
        binary = F.safe(binary)
        actual_hash, binary_identity = F.sha(binary), C.identity(binary)
    except (OSError, ValueError) as error:
        raise C.Pending("binary_unavailable", str(error)) from error
    if actual_hash != expected_hash:
        raise C.Pending("binary_pin", "Git executable SHA256 mismatch")
    if type(deadline_ns) is not int or deadline_ns <= time.monotonic_ns():
        raise C.Pending("deadline", "original collection deadline expired")
    area = frame / "git-object-proof"
    area.mkdir()
    for name in ("objects", "commands", "views"):
        (area / name).mkdir()
    packages, admins, views = {}, {}, {}
    total = count = 0
    pending = None
    try:
        for package in metadata["packages"]:
            source = package.get("source")
            if not isinstance(source, str) or not source.startswith("git+"):
                continue
            E.package_id(package)
            if (not re.fullmatch(r"git\+[^#]+#[0-9a-f]{40}", source)
                    or E.identity(package) not in lock or package["id"] in packages):
                raise ValueError("Git metadata/lock identity mismatch")
            revision = source.rsplit("#", 1)[1]
            root = F.safe(Path(package["manifest_path"])).parent
            candidates = [p for p in (root, *root.parents)
                          if p.parent.parent.name == "checkouts" and p.parent.parent.parent.name == "git"
                          and re.fullmatch(r"[0-9a-f]{7,40}", p.name) and revision.startswith(p.name)]
            if len(candidates) != 1:
                raise C.Pending("checkout_binding", "metadata checkout root binding pending")
            checkout = candidates[0]
            gitdir, objects_dir = F.safe(checkout / ".git", directory=True), F.safe(checkout / ".git/objects", directory=True)
            for forbidden in (gitdir / "commondir", objects_dir / "info/alternates",
                              objects_dir / "info/http-alternates", gitdir / "shallow"):
                if forbidden.exists() or forbidden.is_symlink():
                    raise C.Pending("external_object_store", "external/partial object store not admitted")
            pack = objects_dir / "pack"
            if pack.exists() and any(p.name.endswith(".promisor") for p in F.safe(pack, directory=True).iterdir()):
                raise C.Pending("external_object_store", "promisor object store not admitted")
            view = area / "views" / str(len(views) + 1)
            view.mkdir(); (view / "objects").mkdir(); (view / "refs").mkdir()
            views[package["id"]] = {"path": str(view), "object_directory": str(objects_dir),
                "files": {"HEAD": F.write(view / "HEAD", revision.encode() + b"\n"),
                          "config": F.write(view / "config", C.VIEW_CONFIG)}}
            objects = {}
            record = {"revision": revision, "package_path": str(root.relative_to(checkout)), "objects": objects}
            G.checkout_root(record, root)

            def read(oid, kind):
                nonlocal count, total
                if oid not in objects:
                    count += 1
                    if count > C.OBJECT_COUNT:
                        raise C.Pending("object_cap", "collector object count cap")
                    if F.sha(binary) != expected_hash or C.identity(binary) != binary_identity:
                        raise C.Pending("binary_pin", "Git executable changed before command")
                    payload = C.capture(binary, view, kind, oid, area / "commands" / str(count), deadline_ns,
                                        object_directory=objects_dir)
                    if F.sha(binary) != expected_hash or C.identity(binary) != binary_identity:
                        raise C.Pending("binary_pin", "Git executable changed during command")
                    raw = kind.encode() + b" " + str(len(payload)).encode() + b"\0" + payload
                    total += len(raw)
                    if total > C.TOTAL_CAP:
                        raise C.Pending("total_byte_cap", "collector aggregate byte cap")
                    if hashlib.sha1(raw).hexdigest() != oid:
                        raise ValueError("cat-file canonical Git object SHA mismatch")
                    destination = area / "objects" / oid
                    descriptor = F.descriptor(destination) if destination.exists() else F.write(destination, raw)
                    if F.receipt(descriptor) != raw:
                        raise ValueError("existing object differs")
                    objects[oid] = descriptor
                return G.object_bytes(oid, objects, kind)

            if alias:
                from . import msrv_git_alias as A
                read(revision, "commit")
                scope = A.derive_scope(record, root, read)
                G.validate_objects(frame, objects)
                packages[package["id"]], admins[package["id"]] = record, A.observe_scope(record, root, scope).to_json()
                continue
            first = read(revision, "commit").split(b"\n", 1)[0]
            if not re.fullmatch(rb"tree [0-9a-f]{40}", first):
                raise ValueError("commit root tree missing")
            tree = first[5:].decode()
            for part in G.package_parts(record["package_path"]):
                mode, tree = G.parse_rows(read(tree, "tree"))[part.encode("utf-8")]
                if mode != b"40000":
                    raise ValueError("package ancestor not tree")
            work, expanded = [(tree, 0)], 0
            while work:
                oid, depth = work.pop(); expanded += 1
                if depth > 128 or expanded > C.OBJECT_COUNT:
                    raise C.Pending("tree_cap", "tree depth/expansion cap")
                rows = G.parse_rows(read(oid, "tree"))
                work.extend((child, depth + 1) for mode, child in rows.values() if mode == b"40000")
            G.validate_objects(frame, objects)
            admin = G.admin_snapshot(record, root)
            files = G.package_tree(record, root, admin)
            packages[package["id"]], admins[package["id"]] = record, {"admin": admin, "files": G.source_details(files, admin)}
        F.dump(frame / "git-source-proof.json", {"schema": "kle-sdk-git-objects-v2" if alias else "kle-sdk-git-objects-v1", "packages": packages})
        F.dump(frame / "git-source-admin.json", {"schema": "kle-sdk-git-admin-v2" if alias else "kle-sdk-git-admin-v1", "packages": admins})
        authenticated = (A.source_map_v2 if alias else G.source_map)(frame, metadata, lock) if alias else G.source_map(frame, metadata, lock)
    except (C.Pending, ValueError, KeyError, OSError, UnicodeError) as error:
        pending = {"kind": getattr(error, "kind", "authentication_failure"), "exception": type(error).__name__, "detail": str(error)}
        authenticated = {}
    inventory = F.inventory(F.tree_files(area))
    for name in ("git-source-proof.json", "git-source-admin.json"):
        if (frame / name).exists():
            F.merge(inventory, F.inventory([frame / name]))
    receipt = {"schema": "kle-sdk-git-collector-v3", "status": "pending" if pending else "collected", "pending": pending,
               "binary": {"path": str(binary), "sha256": expected_hash, "identity": binary_identity}, "views": views,
               "deadline_ns": deadline_ns, "objects": count, "canonical_bytes": total,
               "artifact_sha256": inventory, "artifact_seal": F.canonical(inventory)}
    F.dump(frame / "git-collector-receipt.json", receipt)
    if pending:
        raise C.Pending(pending["kind"], pending["detail"])
    from .msrv_git_verify import _revalidate
    return _revalidate(frame, metadata, lock, binary, expected_hash, _alias=alias)
