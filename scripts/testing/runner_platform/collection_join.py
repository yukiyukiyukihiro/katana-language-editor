"""Join actual definitions and exact aliases before selecting native obligations."""

from pathlib import PurePosixPath

from .definition_paths import source_id
from .common import InventoryError


def candidate_source(rows, child, observed):
    source = source_id(observed["definition_file"], observed["definition_qualname"])
    row = rows.get(source)
    if row is None or observed["definition_hash"] != row["definition_hash"]:
        raise InventoryError(f"unknown runtime definition: {source}")
    if row["collection_mode"] != child["mode"]:
        raise InventoryError("runtime collection mode differs")
    if child["mode"] == "main_only" and observed["definition_file"] != child["script"]:
        raise InventoryError("runtime script binding differs")
    if observed["method"] != source.rsplit(".", 1)[1]:
        raise InventoryError("runtime method differs")
    file = PurePosixPath(observed["definition_file"])
    normal = ".".join(file.with_suffix("").parts[2:]) + "." + observed["definition_qualname"]
    aliases = row["runtime_aliases"] or [normal]
    if observed["runtime_id"] not in aliases:
        raise InventoryError(f"unknown runtime alias: {observed['runtime_id']}")
    return source


def join_candidates(inventory, plan, observations):
    rows = {row["source_id"]: row for row in inventory["rows"]}
    native = {source for source, _ in plan["required_pairs"]}
    seen, runtime_ids = set(), set()
    for child, candidates in observations:
        for observed in candidates:
            source = candidate_source(rows, child, observed)
            if source in seen or observed["runtime_id"] in runtime_ids:
                raise InventoryError("duplicate runtime candidate")
            seen.add(source)
            runtime_ids.add(observed["runtime_id"])
            if source in native and (observed["skipped"] or observed["expected_failure"]):
                raise InventoryError("native required candidate declares skip/expectedFailure")
    expected = {source for source, row in rows.items()
                if row["collection_mode"] == "discover" or source in native}
    if seen != expected or not native or not native <= seen:
        raise InventoryError(f"missing collection candidates: {sorted(expected - seen)}")
    return sorted(native)
