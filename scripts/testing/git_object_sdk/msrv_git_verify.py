"""Pure complete collector-domain verification; never starts Git or writes files."""

import os
from pathlib import Path
import re

from . import msrv_files as F, msrv_git as G, msrv_git_collect as C


def shape(value, keys, label):
    if not isinstance(value, dict) or set(value) != set(keys.split()):
        raise ValueError(label + " schema")


def integer(value, minimum=0):
    if type(value) is not int or value < minimum:
        raise ValueError("strict integer required")
    return value


def descriptor(value, expected):
    shape(value, "path sha256", "descriptor")
    if (value["path"] != str(expected) or not isinstance(value["sha256"], str)
            or not re.fullmatch(r"[0-9a-f]{64}", value["sha256"])):
        raise ValueError("descriptor exact path/hash schema")
    return F.receipt(value)


def layout(area, files, directories):
    observed_files = set(F.tree_files(area))
    observed_directories = {area}
    for directory, children, _ in os.walk(area, followlinks=False, onerror=F.walk_error):
        for child in children:
            observed_directories.add(F.safe(Path(directory) / child, directory=True))
    if observed_files != files or observed_directories != directories:
        raise ValueError("complete collector artifact/layout domain differs")


def reachable(record):
    objects = record["objects"]
    needed = {record["revision"]}
    commit = G.object_bytes(record["revision"], objects, "commit")
    tree = commit.split(b"\n", 1)[0][5:].decode("ascii")
    for part in G.package_parts(record["package_path"]):
        needed.add(tree)
        mode, tree = G.tree_rows(tree, objects)[part.encode("utf-8")]
        if mode != b"40000":
            raise ValueError("package ancestor not tree")
    work = [(tree, 0)]
    expanded = 0
    while work:
        tree, depth = work.pop()
        expanded += 1
        if depth > 128 or expanded > C.OBJECT_COUNT:
            raise ValueError("complete object traversal cap")
        needed.add(tree)
        work.extend((oid, depth + 1) for mode, oid in G.tree_rows(tree, objects).values() if mode == b"40000")
    if set(objects) != needed:
        raise ValueError("exact reachable object domain differs")


def _revalidate(frame, metadata, lock, binary, expected_hash, *, _alias=False):
    frame = F.safe(frame, directory=True)
    receipt_path = frame / "git-collector-receipt.json"
    receipt_hash = F.sha(receipt_path)
    receipt = F.load(receipt_path)
    shape(receipt, "schema status pending binary views deadline_ns objects canonical_bytes "
          "artifact_sha256 artifact_seal", "collector")
    if (receipt["schema"] != "kle-sdk-git-collector-v3" or receipt["status"] != "collected"
            or receipt["pending"] is not None):
        raise ValueError("collector is not a successful complete receipt")
    shape(receipt["binary"], "path sha256 identity", "binary")
    shape(receipt["binary"]["identity"], "device inode size mtime_ns ctime_ns mode", "binary identity")
    for number in receipt["binary"]["identity"].values():
        integer(number)
    binary_identity = C.identity(binary)
    if (receipt["binary"] != {"path": str(binary), "sha256": expected_hash, "identity": binary_identity}
            or F.sha(binary) != expected_hash):
        raise ValueError("fixed Git binary identity/hash differs")
    deadline = integer(receipt["deadline_ns"], 1)
    count = integer(receipt["objects"])
    if count > C.OBJECT_COUNT or integer(receipt["canonical_bytes"]) > C.TOTAL_CAP:
        raise ValueError("collector caps")
    if not isinstance(receipt["views"], dict) or not isinstance(receipt["artifact_sha256"], dict):
        raise ValueError("collector maps required")
    if (not isinstance(receipt["artifact_seal"], str)
            or receipt["artifact_seal"] != F.canonical(receipt["artifact_sha256"])):
        raise ValueError("collector artifact seal differs")

    # 既存commit/tree/package/liveblob認証とadminの厳密比較を先に行う。
    if _alias:
        from .msrv_git_alias import source_map_v2
        authenticated = source_map_v2(frame, metadata, lock)
    else:
        authenticated = G.source_map(frame, metadata, lock)
    proof = F.load(frame / "git-source-proof.json")
    shape(proof, "schema packages", "source proof")
    admin = F.load(frame / "git-source-admin.json")
    shape(admin, "schema packages", "source admin")
    if (proof["schema"] != ("kle-sdk-git-objects-v2" if _alias else "kle-sdk-git-objects-v1") or not isinstance(proof["packages"], dict)
            or admin["schema"] != ("kle-sdk-git-admin-v2" if _alias else "kle-sdk-git-admin-v1") or not isinstance(admin["packages"], dict)
            or set(admin["packages"]) != set(proof["packages"])):
        raise ValueError("source proof/admin schema/domain differs")
    if set(receipt["views"]) != set(proof["packages"]):
        raise ValueError("complete view/package domain differs")
    packages = {p["id"]: p for p in metadata["packages"] if isinstance(p.get("source"), str)
                and p["source"].startswith("git+")}
    if set(packages) != set(proof["packages"]):
        raise ValueError("metadata/proof complete domain differs")
    area = F.safe(frame / "git-object-proof", directory=True)
    files = set()
    directories = {area, area / "commands", area / "objects", area / "views"}
    expected_pairs = set()
    object_kinds = {}
    views = {}
    total = 0
    for package_id in proof["packages"]:
        record = proof["packages"][package_id]
        if _alias:
            from .msrv_git_alias import derive_scope
            scope = derive_scope(record, F.safe(packages[package_id]["manifest_path"]).parent,
                                 lambda oid, kind: G.object_bytes(oid, record["objects"], kind))
            if set(record["objects"]) != scope.needed_objects:
                raise ValueError("exact reachable alias object domain differs")
        else:
            reachable(record)
        item = receipt["views"][package_id]
        shape(item, "path object_directory files", "object view")
        # JSONはkey sortされるため、順序ではなく全viewの一意な連番domainを後で照合する。
        view = F.safe(item["path"], directory=True)
        if view.parent != area / "views" or not re.fullmatch(r"[1-9][0-9]*", view.name):
            raise ValueError("object view outside current frame")
        if str(view) in views:
            raise ValueError("aliased object view")
        checkout = G.checkout_root(record, F.safe(packages[package_id]["manifest_path"]).parent)
        object_directory = F.safe(checkout / ".git/objects", directory=True)
        if item["object_directory"] != str(object_directory):
            raise ValueError("object store binding differs")
        shape(item["files"], "HEAD config", "fixed view files")
        for name, raw in (("HEAD", record["revision"].encode() + b"\n"), ("config", C.VIEW_CONFIG)):
            path = view / name
            if descriptor(item["files"][name], path) != raw:
                raise ValueError("fixed object view bytes differ")
            files.add(path)
        directories.update((view, view / "objects", view / "refs"))
        views[str(view)] = item
        for oid, value in record["objects"].items():
            path = area / "objects" / oid
            raw = descriptor(value, path)
            kind = raw.partition(b" ")[0].decode("ascii")
            if kind not in ("commit", "tree"):
                raise ValueError("canonical object kind")
            if len(G.object_bytes(oid, record["objects"], kind)) > C.OBJECT_CAP:
                raise ValueError("canonical object cap")
            object_kinds[(str(view), oid)] = (kind, raw)
            expected_pairs.add((str(view), oid))
            files.add(path)
            total += len(raw)
    if {Path(p).name for p in views} != {str(i) for i in range(1, len(views) + 1)}:
        raise ValueError("complete numbered view domain differs")
    if count != len(expected_pairs) or total != receipt["canonical_bytes"]:
        raise ValueError("collector object count/bytes differs")
    seen = set()
    for index in range(1, count + 1):
        directory = area / "commands" / str(index)
        directories.add(directory)
        path = directory / "command.json"
        row = F.load(path)
        shape(row, "argv cwd object_directory input_oid kind deadline_ns started_ns finished_ns "
              "wall_started_ns wall_finished_ns exit_code exception completed stdout stderr", "command")
        if not isinstance(row["cwd"], str) or not isinstance(row["input_oid"], str):
            raise ValueError("command identity types")
        pair = (row["cwd"], row["input_oid"])
        if pair not in expected_pairs or pair in seen:
            raise ValueError("command/object/view exact domain differs")
        seen.add(pair)
        kind, raw = object_kinds[pair]
        if (row["kind"] != kind or row["object_directory"] != views[row["cwd"]]["object_directory"]
                or row["argv"] != [str(binary), "--git-dir=" + row["cwd"], "cat-file", kind, pair[1]]
                or type(row["completed"]) is not bool or not row["completed"]
                or type(row["exit_code"]) is not int or row["exit_code"] != 0
                or row["exception"] is not None or type(row["deadline_ns"]) is not int
                or row["deadline_ns"] != deadline):
            raise ValueError("fixed successful command contract differs")
        started = integer(row["started_ns"], 1)
        finished = integer(row["finished_ns"], started)
        if finished > deadline:
            raise ValueError("command exceeded original deadline")
        integer(row["wall_finished_ns"], integer(row["wall_started_ns"], 1))
        stdout = descriptor(row["stdout"], directory / "stdout")
        stderr = descriptor(row["stderr"], directory / "stderr")
        if (len(stdout) > C.OBJECT_CAP or len(stderr) > C.STDERR_CAP
                or raw != kind.encode() + b" " + str(len(stdout)).encode() + b"\0" + stdout):
            raise ValueError("raw command/canonical object mismatch")
        files.update((path, directory / "stdout", directory / "stderr"))
    if seen != expected_pairs:
        raise ValueError("missing command/object pair")
    layout(area, files, directories)
    artifact_files = files | {frame / "git-source-proof.json", frame / "git-source-admin.json"}
    inventory = F.inventory(artifact_files)
    if inventory != receipt["artifact_sha256"]:
        raise ValueError("complete artifact hash/domain differs")
    if (F.sha(receipt_path) != receipt_hash or F.sha(binary) != expected_hash
            or C.identity(binary) != binary_identity):
        raise ValueError("receipt/binary changed during verification")
    F.merge(authenticated, inventory)
    F.merge(authenticated, {str(receipt_path): receipt_hash})
    return authenticated


def revalidate_and_source_map(frame, metadata, lock):
    return _revalidate(frame, metadata, lock, C.GIT, C.GIT_SHA256)


def revalidate_fixture(frame, metadata, lock, *, fixture_scope, binary, expected_hash):
    scope = F.safe(fixture_scope, directory=True)
    if not F.safe(frame, directory=True).is_relative_to(scope):
        raise ValueError("fixture frame outside own scope")
    for package in metadata["packages"]:
        if not F.safe(package["manifest_path"]).is_relative_to(scope):
            raise ValueError("fixture source outside own scope")
    return _revalidate(frame, metadata, lock, binary, expected_hash)


def revalidate_alias_and_source_map(frame, metadata, lock):
    return _revalidate(frame, metadata, lock, C.GIT, C.GIT_SHA256, _alias=True)


def revalidate_alias_fixture(frame, metadata, lock, *, fixture_scope, binary, expected_hash):
    scope = F.safe(fixture_scope, directory=True)
    if not F.safe(frame, directory=True).is_relative_to(scope):
        raise ValueError("fixture frame outside own scope")
    for package in metadata["packages"]:
        if not F.safe(package["manifest_path"]).is_relative_to(scope):
            raise ValueError("fixture source outside own scope")
    return _revalidate(frame, metadata, lock, binary, expected_hash, _alias=True)
