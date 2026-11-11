"""Bind both original child byte streams, not reserialized substitutes."""

import re
import os
import stat

from .app_contract import parse
from .contract import frames, keys, require, strict_json
from .native_cases import CASES, MANIFEST_SHA256, validate_partition
from .source import digest, packed

ENTRY_FIELDS = ("case_id", "target", "test_id", "record_label", "child_path", "child_sha256",
                "session_token", "child")


def child(raw, case, sha, run_id, attempt, token):
    require(type(token) is str and re.fullmatch(r"[A-Za-z0-9_-]+", token), "invalid native token")
    require(type(raw) is bytes and 0 < len(raw) <= case["limit"], "native child byte limit")
    return frames(strict_json(raw)) if case["case_id"] == "L" else parse(raw, sha, run_id, attempt, token)


def entry(case, raw, sha, run_id, attempt, token):
    value = child(raw, case, sha, run_id, attempt, token)
    return dict(case_id=case["case_id"], target=case["target"], test_id=case["test_id"],
                record_label=case["label"], child_path=case["child_path"], child_sha256=digest(raw),
                session_token=token, child=value)


def child_bytes(directory, case):
    parent = directory / "evidence"
    path = directory / case["child_path"]
    require(not parent.is_symlink() and not path.is_symlink(), "symlink native evidence")
    folder, before = parent.stat(), path.lstat()
    require(stat.S_ISDIR(folder.st_mode) and stat.S_ISREG(before.st_mode) and before.st_nlink == 1 and
            0 < before.st_size <= case["limit"], "invalid native evidence file")
    with path.open("rb") as stream:
        opened = os.fstat(stream.fileno())
        require((before.st_dev, before.st_ino) == (opened.st_dev, opened.st_ino), "native evidence replaced")
        raw = stream.read(case["limit"] + 1)
    after, final_folder = path.lstat(), parent.stat()
    require(not path.is_symlink() and not parent.is_symlink() and
            (after.st_dev, after.st_ino, after.st_size, after.st_nlink) ==
            (before.st_dev, before.st_ino, len(raw), 1) and
            (folder.st_dev, folder.st_ino) == (final_folder.st_dev, final_folder.st_ino),
            "native evidence changed while reading")
    return raw


def validate_cases(value, directory, system):
    require(value["native_case_manifest_sha256"] == MANIFEST_SHA256, "native registry drift")
    validate_partition(value["native_partition"], system)
    rows = value["native_cases"]
    require(type(rows) is list, "invalid native cases")
    if value["mode"] != "native":
        require(rows == [] and value["native_ids"] == [] and value["frames"] is None,
                "ordinary receipt cannot attest native cases")
        return
    require(system == "Darwin" and len(rows) == 2, "both Mac native children required")
    tokens = []
    for case, row in zip(CASES, rows):
        keys(row, ENTRY_FIELDS)
        raw = child_bytes(directory, case)
        expected = entry(case, raw, value["checkout_sha"], value["run_id"],
                         value["run_attempt"], row["session_token"])
        require(packed(row) == packed(expected), "native child byte/identity mismatch")
        tokens.append(row["session_token"])
    require(len(set(tokens)) == 2, "separate native sessions required")
    require(value["frames"] == rows[0]["child"], "legacy top frames drift")
