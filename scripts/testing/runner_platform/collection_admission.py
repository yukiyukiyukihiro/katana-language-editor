"""Check independently reviewed bytes; never create or refresh admission."""

import ast
import sys
from pathlib import Path

from .collection_contract import ADMISSION
from .common import InventoryError, digest, read_json
from .schema import validate_schema
from .sources import checked, source_files


def manifest(root):
    return [{"path": path.relative_to(root).as_posix(), "sha256": digest(path.read_bytes())}
            for path in source_files(root)]


def admission(root):
    document = read_json(checked(root, root / ADMISSION))
    validate_schema(document, "collection_admission")
    actual = manifest(root)
    reviewed = [item for item in actual if item["path"] != ADMISSION]
    if document["files"] != reviewed:
        raise InventoryError("reviewed collection admission file-set/hash mismatch")
    names = sys.stdlib_module_names | set(sys.builtin_module_names)
    for item in actual:
        path = Path(item["path"])
        if not item["path"].startswith("scripts/testing/"):
            continue
        relative = path.parts[2:]
        top_level = relative[0] if len(relative) > 1 else path.stem
        if top_level in names and (len(relative) > 1 or path.suffix == ".py"):
            raise InventoryError(f"stdlib shadow in admitted import path: {path}")
    from .collection_safety import case_boundaries
    case_boundaries(root, actual)
    return actual


def require_hook(root, script):
    from .ast_inventory import imports
    from .main_entry import main_entry
    path = checked(root, root / script)
    tree = ast.parse(path.read_bytes(), filename=script)
    main_entry(tree, script, imports(tree)[0], require_collection_hook=True)
