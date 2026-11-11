"""D08-only source expectations over the unchanged Bv3 discovery/results."""

from pathlib import Path

from .contract import HOST_TARGET, keys, require, strict_json

PREFIX = "workspace_navigation_coordinator::document_selection::tests::group_dispatch::aliases::unix::"
CONTEXTS = {"Linux": "linux", "Darwin": "macos", "Windows": "non_unix"}


def required(system):
    require(system in CONTEXTS, "unknown D08 compile OS; no Bv3 OS expansion")
    path = Path(__file__).parent.parent / "host_d08_capability.json"
    table = strict_json(path.read_bytes())
    keys(table, ("schema", "scope_prefix", "source_path", "expected_ids", "classification"))
    require(table["schema"] == 1 and table["scope_prefix"] == PREFIX, "D08 table schema/scope drift")
    keys(table["expected_ids"], ("linux", "macos", "other_unix", "non_unix"))
    keys(table["classification"], table["expected_ids"])
    for context, ids in table["expected_ids"].items():
        require(type(ids) is list and all(type(name) is str and name.startswith(PREFIX) for name in ids),
                "invalid literal D08 IDs")
        require(len(ids) == len(set(ids)) == (0 if context == "non_unix" else 3), "D08 table cardinality")
    return {(HOST_TARGET, name) for name in table["expected_ids"][CONTEXTS[system]]}


def listed(system, rows):
    actual = {row for row in rows if row[1].startswith(PREFIX)}
    require(actual == required(system), "D08 compiled QName set differs from closed OS table")


def observed(system, inventory, passed):
    listed(system, inventory)
    actual = {row for row in passed if row[1].startswith(PREFIX)}
    require(actual == required(system), "D08 passed QName set differs from closed OS table")
