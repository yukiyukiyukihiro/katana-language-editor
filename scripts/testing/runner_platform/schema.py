"""Validate the local JSON Schema subset and cross-record invariants."""

import re
from pathlib import Path

from .common import ALIASES, InventoryError, digest, packed, read_json, safe_path, valid_id


def _schema_context(value, definitions):
    # 順序付きの子tokenだけをinternし、共有containerは従来経路へ戻す。
    tokens, objects, seen = {}, {}, set()
    counts = dict.fromkeys(("nodes", "edges", "object_keys", "intern_lookups",
                            "intern_writes", "hash_slots", "object_writes",
                            "requests", "memo_hits", "memo_misses", "memo_writes",
                            "failure_writes", "empty_rule_lookups", "scalar_units"), 0)
    empty = ("dict", ())
    tokens[empty] = 0
    counts["intern_writes"] += 1
    counts["hash_slots"] += 2
    for root in (value, definitions):
        stack = [(root, False)]
        while stack:
            node, closing = stack.pop()
            kind = type(node)
            if not closing:
                counts["nodes"] += 1
                if (kind is not dict and kind is not list and kind is not str
                        and kind is not int and kind is not bool and kind is not type(None)):
                    return None
                if kind is dict or kind is list:
                    if id(node) in seen:
                        return None
                    seen.add(id(node))
                    stack.append((node, True))
                    if kind is dict:
                        if any(type(key) is not str for key in node):
                            return None
                        counts["object_keys"] += len(node)
                        counts["edges"] += 2 * len(node)
                        for key, item in reversed(tuple(node.items())):
                            stack.append((item, False))
                            stack.append((key, False))
                    else:
                        counts["edges"] += len(node)
                        stack.extend((item, False) for item in reversed(node))
                    continue
            if kind is dict:
                children = tuple(token for key, item in node.items()
                                 for token in (objects[id(key)][1], objects[id(item)][1]))
                key = ("dict", children)
                counts["hash_slots"] += 2 + len(children)
            elif kind is list:
                children = tuple(objects[id(item)][1] for item in node)
                key = ("list", children)
                counts["hash_slots"] += 2 + len(children)
            else:
                key = (kind.__name__, node)
                counts["hash_slots"] += 2
                counts["scalar_units"] += len(node) if kind is str else (
                    max(1, (node.bit_length() + 7) // 8) if kind is int else 1)
            counts["intern_lookups"] += 1
            token = tokens.get(key)
            if token is None:
                token = len(tokens)
                tokens[key] = token
                counts["intern_writes"] += 1
            # node自体も保持し、一時objectのid再利用を同値性に使わない。
            objects[id(node)] = (node, token)
            counts["object_writes"] += 1
    return {"definitions": definitions, "tokens": tokens, "objects": objects,
            "memo": {}, "counts": counts, "empty": 0}


def _matches(value, rule, definitions, context=None):
    try:
        _check(value, rule, definitions, context)
        return True
    except InventoryError:
        return False


def _check(value, rule, definitions, context=None):
    pair = None
    if context is not None:
        counts = context["counts"]
        counts["requests"] += 1
        if type(rule) is dict and not rule:
            counts["empty_rule_lookups"] += 1
            rule_token = context["empty"]
        else:
            rule_token = context["objects"][id(rule)][1]
        pair = (context["objects"][id(value)][1], rule_token)
        memo = context["memo"]
        if pair in memo:
            counts["memo_hits"] += 1
            failure = memo[pair]
            if failure is not None:
                exception_type, arguments = failure
                raise exception_type(*arguments)
            return
        counts["memo_misses"] += 1
    try:
        if rule is False:
            raise InventoryError("schema forbidden item")
        if "$ref" in rule:
            _check(value, definitions[rule["$ref"].split("/")[-1]], definitions, context)
        types = {"object": dict, "array": list, "string": str,
                 "integer": int, "boolean": bool}
        if "type" in rule and type(value) is not types[rule["type"]]:
            raise InventoryError("schema type mismatch")
        if "const" in rule and (type(value) is not type(rule["const"]) or value != rule["const"]):
            raise InventoryError("schema constant mismatch")
        if "enum" in rule and value not in rule["enum"]:
            raise InventoryError("schema enum mismatch")
        if "not" in rule and _matches(value, rule["not"], definitions, context):
            raise InventoryError("schema forbidden value")
        for child in rule.get("allOf", []):
            _check(value, child, definitions, context)
        if "oneOf" in rule and sum(_matches(value, child, definitions, context) for child in rule["oneOf"]) != 1:
            raise InventoryError("schema oneOf mismatch")
        if "if" in rule:
            branch = "then" if _matches(value, rule["if"], definitions, context) else "else"
            _check(value, rule.get(branch, {}), definitions, context)
        if isinstance(value, dict):
            if not set(rule.get("required", [])) <= set(value):
                raise InventoryError("schema missing fields")
            properties = rule.get("properties", {})
            for key, item in value.items():
                if not isinstance(key, str):
                    raise InventoryError("non-string object key")
                if "propertyNames" in rule:
                    _check(key, rule["propertyNames"], definitions, context)
                child = properties.get(key, rule.get("additionalProperties", {}))
                if child is False:
                    raise InventoryError(f"schema unknown field: {key}")
                _check(item, child, definitions, context)
        if isinstance(value, list):
            if len(value) < rule.get("minItems", 0) or len(value) > rule.get("maxItems", len(value)):
                raise InventoryError("schema array size")
            if rule.get("uniqueItems") and len({packed(item) for item in value}) != len(value):
                raise InventoryError("schema duplicate array item")
            prefix = rule.get("prefixItems", [])
            for index, item in enumerate(value):
                _check(item, prefix[index] if index < len(prefix) else rule.get("items", {}), definitions, context)
            if "contains" in rule and not any(_matches(item, rule["contains"], definitions, context) for item in value):
                raise InventoryError("schema missing array member")
        if isinstance(value, str):
            if len(value) < rule.get("minLength", 0):
                raise InventoryError("schema empty string")
            if "pattern" in rule and re.search(rule["pattern"], value) is None:
                raise InventoryError("schema string pattern")
    except InventoryError as error:
        if context is not None:
            memo[pair] = (type(error), error.args)
            counts["memo_writes"] += 1
            counts["failure_writes"] += 1
        raise
    if context is not None:
        memo[pair] = None
        counts["memo_writes"] += 1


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
