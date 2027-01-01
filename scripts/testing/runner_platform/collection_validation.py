"""Cross-field constraints supplement the strict collection JSON Schema."""

from .common import InventoryError, safe_path, valid_id


def validate_collection_document(document, kind):
    if kind == "collection_admission":
        paths = [item["path"] for item in document["files"]]
        if paths != sorted(set(paths)) or any(not safe_path(path) for path in paths):
            raise InventoryError("admission paths must be safe, ordered and unique")
    if kind in {"collection_context", "collection_observation"}:
        if document["mode"] == "main_only" and not safe_path(document["script"]):
            raise InventoryError("unsafe collection script")
        if document["mode"] == "discover" and document["script"]:
            raise InventoryError("unexpected discovery script")
    if kind == "collection":
        if document["source_before"] != document["source_after"]:
            raise InventoryError("collection source drift")
        if any(not valid_id(source) for source in document["collected_source_ids"]):
            raise InventoryError("invalid collected source ID")
        for source, system in document["foreign_assignments"]:
            if not valid_id(source) or system == document["host_os"]:
                raise InventoryError("invalid foreign assignment")
