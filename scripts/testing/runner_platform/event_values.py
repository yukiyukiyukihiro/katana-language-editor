"""Strict TypedValue validation for native event parameters."""

import math
import keyword
import re

from .event_limits import INT_DIGITS, LONG_TEXT_BYTES, PARAMS, TEXT_BYTES, TYPED_DEPTH, TYPED_ITEMS

_INT = re.compile(r"(?:0|-?[1-9][0-9]*)\Z")
_HEX = re.compile(r"(?:[0-9a-f]{2})*\Z")


def _text(value, limit, label, nonempty=False):
    if (not isinstance(value, str) or (nonempty and not value)
            or len(value.encode("utf-8")) > limit):
        raise ValueError(f"invalid {label} string")


def validate_params(params):
    if not isinstance(params, dict) or len(params) > PARAMS:
        raise ValueError("invalid params")
    for key, value in params.items():
        _text(key, LONG_TEXT_BYTES, "param key", nonempty=True)
        if not key.isidentifier() or keyword.iskeyword(key):
            raise ValueError("invalid param identifier")
        validate_typed(value, 1)


def validate_typed(value, depth=1):
    if depth > TYPED_DEPTH or not isinstance(value, dict):
        raise ValueError("invalid TypedValue depth/object")
    kind = value.get("type")
    if not isinstance(kind, str) or set(value) != _typed_fields(kind):
        raise ValueError("unknown TypedValue shape")
    if kind == "none":
        return
    if kind in {"bool", "int", "str", "bytes", "float"}:
        _validate_scalar(kind, value["value"])
    else:
        _validate_container(kind, value["items"], depth)


def _typed_fields(kind):
    if kind == "none":
        return {"type"}
    if kind in {"bool", "int", "str", "bytes", "float"}:
        return {"type", "value"}
    if kind in {"list", "tuple", "dict"}:
        return {"type", "items"}
    return set()


def _validate_scalar(kind, item):
    if kind == "bool" and type(item) is not bool:
        raise ValueError("bool TypedValue requires exact bool")
    if kind == "int" and (not isinstance(item, str) or len(item.lstrip("-")) > INT_DIGITS
                           or not _INT.fullmatch(item)):
        raise ValueError("noncanonical int TypedValue")
    if kind == "str":
        _text(item, TEXT_BYTES, "TypedValue")
    if kind == "bytes":
        _text(item, TEXT_BYTES, "bytes TypedValue")
        if not _HEX.fullmatch(item):
            raise ValueError("noncanonical bytes TypedValue")
    if kind == "float":
        _validate_float(item)


def _validate_float(item):
    _text(item, TEXT_BYTES, "float TypedValue")
    if item in {"nan", "+inf", "-inf"}:
        return
    if not isinstance(item, str):
        raise ValueError("invalid float TypedValue")
    try:
        number = float.fromhex(item)
    except (ValueError, OverflowError) as exc:
        raise ValueError("invalid float TypedValue") from exc
    if not math.isfinite(number) or number.hex() != item:
        raise ValueError("noncanonical float TypedValue")


def _validate_container(kind, items, depth):
    if not isinstance(items, list) or len(items) > TYPED_ITEMS:
        raise ValueError("invalid TypedValue items")
    if kind in {"list", "tuple"}:
        for child in items:
            validate_typed(child, depth + 1)
    else:
        _validate_dict_items(items, depth)


def _validate_dict_items(items, depth):
    seen = []
    for pair in items:
        if not isinstance(pair, dict) or set(pair) != {"key", "value"}:
            raise ValueError("invalid typed dict entry")
        validate_typed(pair["key"], depth + 1)
        if any(_same_key(pair["key"], previous) for previous in seen):
            raise ValueError("duplicate typed dict key")
        seen.append(pair["key"])
        validate_typed(pair["value"], depth + 1)


def _same_key(left, right):
    return left == right
