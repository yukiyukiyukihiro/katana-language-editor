"""Reproduce the known controller's source records without trusting receipts."""

import os
from pathlib import Path

from .common import file_sha, remaining, sha
from .io import capture


def frozen_list_digest(frame):
    record = (frame / "freeze-list-before.sha256").read_text("utf-8").rstrip("\n")
    checksum, separator, name = record.partition("  ")
    if (not separator or name != str(frame / "source.sha256") or len(checksum) != 64
            or any(c not in "0123456789abcdef" for c in checksum)):
        raise ValueError("invalid controller freeze baseline")
    if file_sha(frame / "source.sha256") != checksum:
        raise ValueError("source freeze changed since controller baseline")
    return checksum


def check_freeze(root, frame, expected):
    freeze = frame / "source.sha256"
    if freeze.is_symlink() or file_sha(freeze) != expected:
        raise ValueError("source freeze list changed")
    seen = set()
    for line in freeze.read_text("utf-8").splitlines():
        checksum, separator, name = line.partition("  ")
        if (not separator or len(checksum) != 64
                or any(c not in "0123456789abcdef" for c in checksum)):
            raise ValueError("invalid source freeze record")
        path = Path(name)
        if not path.is_absolute():
            path = root / path
        if root not in path.parents or ".." in path.parts:
            raise ValueError("source freeze path outside root")
        if file_sha(path) != checksum:
            raise ValueError(f"frozen source changed: {name}")
        seen.add(path)
    required = {root / "Cargo.lock", root / "tools/katana-authoring-oracle/Cargo.lock"}
    required.update(root / "scripts/testing" / name for name in (
        "workspace_content_oracle_producer.py", "workspace_content_oracle_controller.py"))
    required.update((root / "scripts/testing").glob("workspace_content_oracle_*.py"))
    for package in ("workspace_content_oracle_producer", "workspace_content_oracle_controller"):
        required.update((root / "scripts/testing" / package).rglob("*.py"))
    required.update(Path(os.fsdecode(path)) for path in (
        frame / "producer-source-paths.nul").read_bytes().split(b"\0") if path)
    if not required <= seen:
        raise ValueError("freeze omits producer/controller/import source")


def check_files(root, frame, context):
    from workspace_content_oracle_controller.generate import verify_generation

    verify_generation(frame)
    if frozen_list_digest(frame) != context["source_freeze_sha256"]:
        raise ValueError("controller freeze context differs from baseline")
    for name in ("prepare.complete", "started-at.txt", "git-state-before.nul"):
        path = frame / name
        if path.is_symlink() or not path.is_file():
            raise ValueError("controller prepare/start/snapshot evidence missing")
    if file_sha(frame / "git-state-before.nul") != context["source_snapshot_sha256"]:
        raise ValueError("controller baseline source snapshot changed")
    if (file_sha(root / "Cargo.lock") != context["root_lock_sha256"]
            or file_sha(frame / "Cargo.lock.before") != context["root_lock_sha256"]
            or file_sha(root / "tools/katana-authoring-oracle/Cargo.lock")
            != context["oracle_lock_sha256"]):
        raise ValueError("prepared root/oracle lock changed")
    check_freeze(root, frame, context["source_freeze_sha256"])


def source_records(root, paths, deleted):
    records = bytearray()
    for raw in sorted(set(paths) - {b"Cargo.lock", b""}):
        path = root / os.fsdecode(raw)
        if path.is_symlink():
            records.extend(b"symlink\0" + raw + b"\0" + os.fsencode(os.readlink(path)) + b"\n\0")
        elif path.is_file():
            records.extend(b"file\0" + raw + b"\0" + file_sha(path).encode("ascii") + b"\0")
        elif path.is_dir():
            records.extend(b"directory\0" + raw + b"\0")
        else:
            records.extend(b"other\0" + raw + b"\0")
    for raw in sorted(set(deleted) - {b"Cargo.lock", b""}):
        records.extend(b"deleted-tracked\0" + raw + b"\0")
    return bytes(records)


def check_sources(root, frame, context, label, owner):
    check_files(root, frame, context)
    deadline = context["deadline_monotonic"]
    listed, code = capture(["git", "ls-files", "--cached", "--others",
                            "--exclude-standard", "-z"], root, frame,
                           label + "-paths", deadline, owner)
    deleted, deleted_code = capture(["git", "ls-files", "--deleted", "-z"], root,
                                   frame, label + "-deleted", deadline, owner)
    if code or deleted_code:
        raise ValueError("current Git source enumeration failed")
    records = source_records(root, listed.split(b"\0"), deleted.split(b"\0"))
    with (frame / (label + ".snapshot.nul")).open("xb") as stream:
        stream.write(records)
    current = sha(records)
    if current != context["source_snapshot_sha256"]:
        raise ValueError("source contents or path set changed")
    check_files(root, frame, context)
    remaining(deadline)
    return current
