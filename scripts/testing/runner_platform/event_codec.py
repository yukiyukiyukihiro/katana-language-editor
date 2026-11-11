"""Bounded strict JSON codec for passive native event artifacts."""

import hashlib
import json
import math

from .common import InventoryError
from .event_limits import JSON_DEPTH, JSON_INT_DIGITS, JSON_NODES, OBJECT_KEYS, RAW_BYTES
from .event_shapes import validate_envelope


def decode_events(raw: bytes) -> dict:
    """Decode and validate one bounded event envelope without side effects."""
    sha = _raw_sha256(raw)
    try:
        if type(raw) is not bytes or len(raw) > RAW_BYTES:
            raise ValueError("raw input exceeds size bound or is not bytes")
        source = raw.decode("utf-8", errors="strict")
        _preflight_depth(source)
        value = json.loads(source, object_pairs_hook=_object,
                           parse_constant=lambda token: _reject(f"nonfinite token {token}"),
                           parse_float=_float, parse_int=_integer)
        if _nodes(value) > JSON_NODES:
            raise ValueError("JSON node limit exceeded")
        return validate_envelope(value)
    except (UnicodeError, json.JSONDecodeError, ValueError, TypeError, OverflowError,
            RecursionError) as exc:
        raise InventoryError(f"invalid event JSON: {exc}; raw_sha256={sha}") from exc


def _raw_sha256(raw):
    # 型拒否より先に呼ぶため、入力由来のbuffer callbackを実行しない。
    if issubclass(type(raw), bytes):
        raw = bytes.__bytes__(raw)
    elif type(raw) not in (bytearray, memoryview):
        raw = b""
    try:
        return hashlib.sha256(raw).hexdigest()
    except (TypeError, ValueError, BufferError):
        return hashlib.sha256(b"").hexdigest()


def _object(pairs):
    if len(pairs) > OBJECT_KEYS:
        raise ValueError("object key limit exceeded")
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate JSON key: {key}")
        result[key] = value
    return result


def _float(token):
    value = float(token)
    if not math.isfinite(value):
        raise ValueError("nonfinite JSON number")
    return value


def _integer(token):
    if len(token) - token.startswith("-") > JSON_INT_DIGITS:
        raise ValueError("JSON integer digit limit exceeded")
    return int(token)


def _reject(message):
    raise ValueError(message)


def _preflight_depth(source):
    depth = 0
    quoted = escaped = False
    for char in source:
        if quoted:
            if escaped:
                escaped = False
            elif char == "\\":
                escaped = True
            elif char == '"':
                quoted = False
        elif char == '"':
            quoted = True
        elif char in "[{":
            depth += 1
            if depth > JSON_DEPTH:
                raise ValueError("JSON depth limit exceeded")
        elif char in "]}":
            depth -= 1


def _nodes(value):
    if isinstance(value, dict):
        return 1 + sum(1 + _nodes(child) for child in value.values())
    if isinstance(value, list):
        return 1 + sum(_nodes(child) for child in value)
    return 1
