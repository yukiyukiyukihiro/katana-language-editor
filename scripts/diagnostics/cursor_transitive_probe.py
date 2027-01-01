"""Traverse authenticated call-hierarchy targets while preserving source boundaries."""
from collections import deque
import hashlib
import tarfile

from cursor_call_hierarchy_probe import FUNCTION_OR_METHOD_KINDS, _contains, _excerpt, _outgoing, _range_sort_key
from locked_registry_source_probe import LockedRegistrySources

MAX_NODES = 256
MAX_CALLS = 2048
STRUCT_KIND = 23
TUPLE_CONSTRUCTORS = {
    ("epaint-0.36.1/src/text/index.rs", "CharIndex"): "pub struct CharIndex(pub usize)",
    ("egui-0.36.1/src/id.rs", "Id"): "pub struct Id(NonZeroU64)",
    ("egui-0.36.1/src/id_salt.rs", "IdSalt"): "pub struct IdSalt(NonZeroU64)",
}


def _identity(item):
    return item["uri"], _range_sort_key(item["selectionRange"])


def _process_node(client, registry, item, direct):
    verified = registry.read(item["uri"])
    if verified is None:
        return None, "outside_locked_registry_sources"
    source, text = verified
    identifier = _excerpt(text, item["selectionRange"], "recursive target identifier")
    _contains(item["range"], item["selectionRange"], "recursive target", nonempty=True)
    declaration = _excerpt(text, item["range"], "recursive target definition")
    if identifier != item["name"]:
        return None, "unverified_callable_name_or_kind"
    if _tuple_constructor(item, source, declaration):
        outgoing = dict(outcome="authenticated_tuple_struct_constructor", calls=[])
    elif item.get("kind") in FUNCTION_OR_METHOD_KINDS:
        outgoing = direct if direct is not None else _outgoing(client, item, text)
    else:
        return None, "unverified_callable_name_or_kind"
    return dict(item=item, source=source, outgoing=outgoing), None


def _tuple_constructor(item, source, declaration):
    expected = TUPLE_CONSTRUCTORS.get((source["member"], item["name"]))
    return (
        item.get("kind") == STRUCT_KIND
        and expected is not None
        and declaration.rstrip(";").splitlines()[-1].strip() == expected
    )


def _record_item(known, pending, conflicts, item):
    key = _identity(item)
    if key not in known:
        known[key] = item
        pending.append(key)
    elif any(known[key].get(field) != item.get(field) for field in ("range", "name", "kind")):
        conflicts.setdefault(key, [])
        if item not in conflicts[key]:
            conflicts[key].append(item)


def follow_cursor_transitive_hierarchy(client, direct, cargo_lock, cargo_home=None):
    registry = LockedRegistrySources(cargo_lock, cargo_home)
    roots = {_identity(entry["root"]): entry["outgoing"] for entry in direct["roots"]}
    known, pending, conflicts = {}, deque(), {}
    for entry in direct["roots"]:
        _record_item(known, pending, conflicts, entry["root"])
    nodes, boundaries = [], []
    visited = call_count = 0
    while pending:
        if visited == MAX_NODES or call_count >= MAX_CALLS:
            boundaries.append(dict(reason="traversal_limit", pending=[known[key] for key in pending]))
            break
        key = pending.popleft()
        item = known[key]
        visited += 1
        try:
            node, reason = _process_node(client, registry, item, roots.get(key))
        except (OSError, ValueError, EOFError, RuntimeError, tarfile.TarError) as error:
            boundaries.append(dict(reason="target_evidence_error", detail=str(error), item=item))
            continue
        if reason is not None:
            boundaries.append(dict(reason=reason, item=item))
            continue
        nodes.append(node)
        outgoing = node["outgoing"]
        if outgoing["outcome"] == "unresolved_null":
            boundaries.append(dict(reason="outgoing_null", item=item))
        calls = outgoing["calls"]
        call_count += len(calls)
        for call in calls:
            _record_item(known, pending, conflicts, call["to"])
    boundaries.extend(dict(reason="conflicting_call_hierarchy_item", item=known[key], alternatives=alternatives)
                      for key, alternatives in conflicts.items())
    return dict(diagnostic_only=True, semantic_complete=False, execution_performed=False,
                transitive_traversal_performed=True, visited=visited, call_count=call_count,
                cargo_lock_sha256=hashlib.sha256(cargo_lock).hexdigest(),
                nodes=nodes, boundaries=boundaries,
                limits=["rust-analyzer host configuration", "locked registry sources only",
                        "macro expansion and dynamic dispatch are not proven"])
