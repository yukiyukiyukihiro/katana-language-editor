"""Join supplied snapshots without launching or importing test bodies."""

from .definition_paths import source_id
from .collection_join import join_candidates
from .common import InventoryError, digest, packed
from .inventory import plan_native
from .schema import validate_schema


def require_equal(actual, expected, label):
    if packed(actual) != packed(expected):
        raise InventoryError(f"event input mismatch: {label}")


def child_groups(inventory, plan, collection):
    native = {source for source, _ in plan["required_pairs"]}
    scripts = {row["source_id"].split("::")[0] for row in inventory["rows"]
               if row["collection_mode"] == "main_only" and row["source_id"] in native}
    expected = {("discover", "")} | {("main_only", script) for script in scripts}
    groups, nonces = {}, set()
    for child in collection["children"]:
        key = (child["mode"], child["script"])
        if key not in expected or key in groups or child["nonce"] in nonces:
            raise InventoryError("event collection child domain/nonce mismatch")
        for field in ("stdout_sha256", "stderr_sha256"):
            require_equal(child[field], digest(b""), "collection child " + field)
        nonces.add(child["nonce"])
        groups[key] = (child, [])
    if set(groups) != expected:
        raise InventoryError("event collection children missing")
    return groups


def rejoin_candidates(inventory, plan, collection):
    rows = {row["source_id"]: row for row in inventory["rows"]}
    groups = child_groups(inventory, plan, collection)
    for candidate in collection["candidates"]:
        source = source_id(candidate["definition_file"], candidate["definition_qualname"])
        if source not in rows:
            raise InventoryError("event collection unknown candidate")
        mode = rows[source]["collection_mode"]
        key = (mode, candidate["definition_file"] if mode == "main_only" else "")
        if key not in groups:
            raise InventoryError("event collection candidate has no child")
        groups[key][1].append(candidate)
    selected = join_candidates(inventory, plan, list(groups.values()))
    require_equal(sorted(collection["collected_source_ids"]), selected, "native ID domain")


def join_events(inventory, policy, plan, collection, envelope):
    validate_schema(plan, "native_plan")
    validate_schema(collection, "collection")
    expected = plan_native(inventory, policy, plan["host_os"])
    require_equal(plan, expected, "current native plan")
    for field in ("host_os", "inventory_digest", "policy_digest"):
        require_equal(collection[field], plan[field], "collection " + field)
    require_equal(collection["plan_digest"], digest(packed(plan)), "collection plan_digest")
    for field in ("source_before", "source_after"):
        require_equal(collection[field], inventory["source_digest"], "collection " + field)
    require_equal(sorted(collection["foreign_assignments"]), sorted(plan["foreign_pairs"]),
                  "foreign pair domain")
    rejoin_candidates(inventory, plan, collection)
    expected_envelope = dict(host_os=plan["host_os"], python=collection["python"],
                             source_digest=inventory["source_digest"],
                             inventory_digest=digest(packed(inventory)),
                             policy_digest=digest(packed(policy)), plan_digest=digest(packed(plan)),
                             collection_digest=digest(packed(collection)))
    for field, value in expected_envelope.items():
        require_equal(envelope[field], value, "envelope " + field)
