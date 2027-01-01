"""Private image filesystem observation contract, without touching disk."""

import stat
from pathlib import PurePosixPath

from .contract import keys, require
from .image_values import byte_array, exact, uint


def entries(value):
    require(type(value) is list and all(type(path) is str and path for path in value),
            "invalid image entries")
    require(value == sorted(set(value)) and {"a.md", "input.jpg"} <= set(value),
            "image entries must be sorted unique with source and document")
    for path in value:
        parsed = PurePosixPath(path)
        require(not parsed.is_absolute() and ".." not in parsed.parts and
                str(parsed) == path and path != "." and "\\" not in path and "\x00" not in path,
                "invalid relative image entry")


def identity(value):
    require(type(value) is list and len(value) == 2, "invalid asset identity")
    for number in value:
        uint(number)


def files(value, case_id, source):
    keys(value, ("document_path", "document_before", "document_after", "asset_path",
                 "asset_before", "asset_after", "entries_before", "entries_after",
                 "asset_directory_before", "asset_directory_after", "identity_before",
                 "identity_after", "temporary_count"))
    exact(value["document_path"], "a.md")
    exact(value["asset_path"], "images/fixed.jpg")
    for key in ("document_before", "document_after"):
        exact(value[key], [97, 98, 99])
    _validate_asset_bytes(value, case_id, source)
    _validate_entries(value, case_id)
    _validate_asset_identity(value, case_id)


def _validate_asset_bytes(value, case_id, source):
    for key in ("asset_before", "asset_after"):
        if value[key] is not None:
            byte_array(value[key])
    insert, failure = case_id == "insert", case_id == "publish-failure"
    exact(value["asset_before"], [111, 108, 100] if failure else None)
    exact(value["asset_after"], source if insert else ([111, 108, 100] if failure else None))


def _validate_entries(value, case_id):
    for key in ("entries_before", "entries_after"):
        entries(value[key])
    exact(value["temporary_count"], 0)
    insert, failure = case_id == "insert", case_id == "publish-failure"
    exact(value["asset_directory_before"], failure)
    exact(value["asset_directory_after"], insert or failure)
    before, after = value["entries_before"], value["entries_after"]
    if insert:
        require("images/fixed.jpg" not in before, "asset already listed before insert")
        exact(after, sorted(before + ["images/fixed.jpg"]))
    else:
        exact(after, before)
        require(("images/fixed.jpg" in before) == failure, "asset entries mismatch")


def _validate_asset_identity(value, case_id):
    failure, insert = case_id == "publish-failure", case_id == "insert"
    for key in ("identity_before", "identity_after"):
        if value[key] is not None:
            identity(value[key])
    if failure:
        identity(value["identity_before"])
        exact(value["identity_after"], value["identity_before"])
    else:
        exact(value["identity_before"], None)
        if insert:
            identity(value["identity_after"])
        else:
            exact(value["identity_after"], None)


def cleanup(value, condition, failure):
    keys(value, ("immutable_during", "immutable_restored", "fixture_closed"))
    exact(value["fixture_closed"], True)
    if not failure:
        exact(value["immutable_during"], None)
        exact(value["immutable_restored"], None)
        exact(condition, None)
        return
    require(uint(value["immutable_during"], 4294967295) & 2 != 0, "missing immutable bit")
    exact(value["immutable_restored"], 0)
    keys(condition, ("asset_mode", "parent_mode", "parent_probe_before", "parent_probe_after"))
    for key, kind in (("asset_mode", stat.S_ISREG), ("parent_mode", stat.S_ISDIR)):
        mode = uint(condition[key], 4294967295)
        require(kind(mode) and mode & 0o222 != 0, "failure must retain writable modes")
    for key in ("parent_probe_before", "parent_probe_after"):
        exact(condition[key], True)
