"""Validate the local JSON Schema subset and cross-record invariants."""

from pathlib import Path

from .definition_paths import definition_path
from .common import ALIASES, InventoryError, digest, packed, read_json, safe_path, valid_id
from .schema_rules import _check, _matches, _schema_context


def validate_schema(document: object, kind: str) -> None:
    collection_kinds = {"collection", "collection_context", "collection_admission", "collection_observation"}
    filename = "collection_schema.json" if kind in collection_kinds else "schema.json"
    schema = read_json(Path(__file__).with_name(filename))
    if kind not in {"policy", "inventory", "diagnostic", "native_plan"} | collection_kinds:
        raise InventoryError(f"unknown document kind: {kind}")
    definitions = schema["$defs"]
    rule = definitions[kind]
    _check(document, rule, definitions, _schema_context(document, definitions) if kind == "policy" else None)
    if kind in collection_kinds:
        from .collection_validation import validate_collection_document
        validate_collection_document(document, kind)
    if kind == "policy":
        for source in document["sources"]:
            if not valid_id(source):
                raise InventoryError(f"invalid policy ID: {source}")
    elif kind == "inventory":
        _inventory(document)
    elif kind == "native_plan":
        pairs = document["required_pairs"] + document["foreign_pairs"]
        if len({packed(pair) for pair in pairs}) != len(pairs):
            raise InventoryError("duplicate plan pair")
        for source, system in pairs:
            if not valid_id(source):
                raise InventoryError("invalid plan source ID")
        if any(system != document["host_os"] for _, system in document["required_pairs"]) or any(
                system == document["host_os"] for _, system in document["foreign_pairs"]):
            raise InventoryError("plan host/pair mismatch")


def _inventory(document):
    manifest = document["source_manifest"]
    paths = [entry["path"] for entry in manifest]
    if any(not safe_path(path) for path in paths) or len(set(paths)) != len(paths):
        raise InventoryError("unsafe or duplicate manifest path")
    if paths != sorted(paths) or digest(packed(manifest)) != document["source_digest"]:
        raise InventoryError("manifest digest/order mismatch")
    ids, aliases = set(), set()
    for row in document["rows"]:
        source = row["source_id"]
        if not valid_id(source) or source in ids or source.split("::")[0] not in paths:
            raise InventoryError("invalid or duplicate inventory ID")
        if definition_path(source) not in paths:
            raise InventoryError("missing physical definition file")
        ids.add(source)
        runtime = row["runtime_aliases"]
        if bool(runtime) != (row["collection_mode"] == "main_only"):
            raise InventoryError("row alias mode mismatch")
        for alias in runtime:
            if alias in aliases:
                raise InventoryError("duplicate runtime alias")
            aliases.add(alias)
        if runtime:
            file, definition = source.split("::")
            cls, method = definition.split(".")
            expected = ALIASES.get(file)
            if not expected or cls != expected[0] or runtime != [f"__main__.{expected[1]}.{method}"]:
                raise InventoryError("invalid main-only alias")
