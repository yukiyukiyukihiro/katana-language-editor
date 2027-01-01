"""Conservative legacy scalar bindings; compound/explicit cases stay pending."""

import json

from .common import InventoryError, packed


def unique_pairs(items):
    result = {}
    for key, value in items:
        if key in result:
            raise InventoryError("duplicate legacy case key")
        result[key] = value
    return result


def reject_constant(value):
    raise InventoryError("nonfinite legacy case constant")


def scalar_value(value):
    if value is None:
        return {"type": "none"}
    kind = {bool: "bool", int: "int", str: "str"}.get(type(value))
    if kind is None:
        raise InventoryError("legacy case has no proven scalar binding")
    encoded = str(value) if kind == "int" else value
    if kind == "int" and len(encoded.lstrip("-")) > 4096:
        raise InventoryError("legacy integer binding exceeds typed bounds")
    return {"type": kind, "value": encoded}


def scalar_case(raw):
    if len(raw.encode("utf-8")) > 65536:
        raise InventoryError("legacy case exceeds binding bounds")
    value = json.loads(raw, object_pairs_hook=unique_pairs, parse_constant=reject_constant)
    if type(value) is not dict or packed(value).decode() != raw:
        raise InventoryError("legacy case is not a canonical parameter object")
    if any(not name.isidentifier() for name in value):
        raise InventoryError("legacy case has invalid parameter name")
    return packed({name: scalar_value(item) for name, item in value.items()})


def expected_cases(obligation):
    if obligation["resolution"] != "literal":
        return None
    try:
        return {scalar_case(raw) for raw in obligation["cases"]}
    except (InventoryError, ValueError, TypeError, UnicodeError, RecursionError, OverflowError):
        # 旧caseの型情報が不足する時は義務を消さず、呼出側で未解決として拒否する。
        return None
