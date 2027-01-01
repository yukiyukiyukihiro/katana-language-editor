"""Static Unit 1 diagnostics: no test imports, collection, or execution."""

import ast
from pathlib import Path

from .ast_inventory import rows_for
from .common import InventoryError, OS, VERSION, digest, packed, read_json
from .schema import validate_schema
from .sources import checked, source_files

_json = read_json


def build_inventory(root: Path) -> dict[str, object]:
    base = root.resolve()
    manifest, trees = [], {}
    for path in source_files(base):
        rel = path.relative_to(base).as_posix()
        raw = checked(base, path).read_bytes()
        manifest.append({"path": rel, "sha256": digest(raw)})
        if rel.startswith("scripts/testing/") and path.suffix == ".py":
            try:
                trees[rel] = ast.parse(raw, filename=rel)
            except (SyntaxError, UnicodeError) as exc:
                raise InventoryError(f"unparseable Python source {rel}: {exc}") from exc
    rows = []
    for rel, tree in trees.items():
        if Path(rel).name.startswith("test_"):
            rows.extend(rows_for(tree, rel, trees))
    inventory = {"schema_version": VERSION, "source_manifest": manifest,
                 "source_digest": digest(packed(manifest)),
                 "rows": sorted(rows, key=lambda row: row["source_id"])}
    validate_schema(inventory, "inventory")
    return inventory


def validate_policy(inventory: dict[str, object], policy: dict[str, object]) -> dict[str, dict[str, object]]:
    validate_schema(inventory, "inventory")
    validate_schema(policy, "policy")
    rows = {row["source_id"]: row for row in inventory["rows"]}
    sources = policy["sources"]
    if set(sources) != set(rows):
        raise InventoryError(f"policy ID domain differs: missing={sorted(set(rows)-set(sources))}, extra={sorted(set(sources)-set(rows))}")
    for source, row in rows.items():
        expected = row["subtest_obligations"]
        declared = sources[source]["subtest_obligations"]
        if len(expected) != len(declared):
            raise InventoryError(f"subTest callsite domain differs: {source}")
        for observed, required in zip(expected, declared):
            if any(observed[field] != required[field] for field in ("callsite", "context_hash")):
                raise InventoryError(f"subTest source/context differs: {source}")
            if observed["resolution"] == "literal":
                if observed != required:
                    raise InventoryError(f"subTest literal cases differ: {source}")
            elif required["resolution"] != "explicit" or not required["cases"]:
                raise InventoryError(f"unresolved subTest requires explicit policy: {source}")
    return sources


def plan_native(inventory: dict[str, object], policy: dict[str, object], host_os: str) -> dict[str, object]:
    if not isinstance(host_os, str) or host_os not in OS:
        raise InventoryError(f"unknown host OS: {host_os}")
    required = validate_policy(inventory, policy)
    pairs = sorted([source, system] for source, entry in required.items() for system in entry["required_os"])
    plan = {"schema_version": VERSION, "kind": "native_plan",
            "inventory_digest": digest(packed(inventory)), "policy_digest": digest(packed(policy)),
            "host_os": host_os, "required_pairs": [pair for pair in pairs if pair[1] == host_os],
            "foreign_pairs": [pair for pair in pairs if pair[1] != host_os], "cross_os_complete": False}
    validate_schema(plan, "native_plan")
    return plan
