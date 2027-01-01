"""Bounded, no-hook producer snapshots; not an execution receipt."""

import keyword
import math

from . import event_limits as bounds
from .event_values import validate_params, validate_typed


DEFAULT_LIMITS = {name.lower(): getattr(bounds, name) for name in (
    "RAW_BYTES", "JSON_DEPTH", "JSON_INT_DIGITS", "JSON_NODES", "OBJECT_KEYS", "EVENTS", "PARAMS",
    "TYPED_ITEMS", "TYPED_DEPTH", "LONG_TEXT_BYTES", "TEXT_BYTES", "INT_DIGITS")}
DEFAULT_LIMITS.update(pending_contexts=4096, helpers=100000, constructors=100000,
                      owner_frames=64, diagnostics=256)


def closed_limits(value):
    if type(value) is not dict or set(value) != set(DEFAULT_LIMITS):
        raise ValueError("limits_domain")
    if any(type(value[key]) is not int or not 0 < value[key] <= maximum
           for key, maximum in DEFAULT_LIMITS.items()):
        raise ValueError("limits_not_tighter")
    return dict(value)


def text(value, limit):
    if type(value) is not str or len(value) > limit:
        raise ValueError("text_type_or_bound")
    size = 0
    for char in value:
        point = ord(char)
        if 0xD800 <= point <= 0xDFFF:
            raise ValueError("invalid_utf8")
        size += 1 if point < 128 else 2 if point < 2048 else 3 if point < 65536 else 4
        if size > limit:
            raise ValueError("text_bound")
    return value


class Snapshot:
    def __init__(self, limits):
        self.limits = limits
        self.nodes = 0
        self.bytes = 0

    def charge(self, nodes=1, size=0):
        if self.nodes + nodes > self.limits["json_nodes"] or self.bytes + size > self.limits["raw_bytes"]:
            raise ValueError("snapshot_budget")
        self.nodes += nodes
        self.bytes += size

    def value(self, value, depth=1, ancestors=()):
        # TypedValueのkey/tag/containerも、payload確保前に保守的な予算へ含める。
        self.charge(nodes=5, size=32)
        if depth > self.limits["typed_depth"]:
            raise ValueError("typed_depth")
        kind = type(value)
        if value is None:
            result = {"type": "none"}
        elif kind is bool:
            result = {"type": "bool", "value": value}
        elif kind is int:
            # 十進文字列の確保前に上限を判定し、処理系の安全制限も維持する。
            if abs(value) >= 10 ** self.limits["int_digits"]:
                raise ValueError("integer_bound")
            digits = max(1, abs(value).bit_length() * 30103 // 100000 + 1)
            while abs(value) >= 10 ** digits:
                digits += 1
            while digits > 1 and abs(value) < 10 ** (digits - 1):
                digits -= 1
            self.charge(size=digits + (value < 0))
            result = {"type": "int", "value": str(value)}
        elif kind is str:
            text(value, self.limits["text_bytes"])
            self.charge(size=json_cost(value, self.limits)[1])
            result = {"type": "str", "value": value}
        elif kind is bytes:
            if len(value) > self.limits["text_bytes"] // 2:
                raise ValueError("bytes_hex_bound")
            self.charge(size=2 * len(value))
            result = {"type": "bytes", "value": value.hex()}
        elif kind is float:
            self.charge(size=32)
            encoded = "nan" if math.isnan(value) else "+inf" if value == math.inf else "-inf" if value == -math.inf else value.hex()
            result = {"type": "float", "value": encoded}
        elif kind is list or kind is tuple or kind is dict:
            if id(value) in ancestors or len(value) > self.limits["typed_items"]:
                raise ValueError("cycle_or_items")
            ancestors += (id(value),)
            if kind is dict:
                self.charge(nodes=3 * len(value), size=32 * len(value))
                items = [{"key": self.value(key, depth + 1, ancestors),
                          "value": self.value(item, depth + 1, ancestors)}
                         for key, item in value.items()]
            else:
                items = [self.value(item, depth + 1, ancestors) for item in value]
            result = {"type": "list" if kind is list else "tuple" if kind is tuple else "dict", "items": items}
        else:
            raise ValueError("unsupported_exact_type")
        validate_typed(result, depth)
        return result

    def params(self, params, chain_type):
        if type(params) is not chain_type or type(params.maps) is not list:
            raise ValueError("params_wrapper")
        if len(params.maps) > self.limits["pending_contexts"]:
            raise ValueError("params_maps_bound")
        self.charge(size=2)
        result = {}
        for scope in params.maps:
            if type(scope) is not dict or len(scope) > self.limits["params"]:
                raise ValueError("params_map")
            for key, value in scope.items():
                text(key, self.limits["long_text_bytes"])
                if not key.isidentifier() or keyword.iskeyword(key):
                    raise ValueError("params_key")
                if key not in result:
                    if len(result) >= self.limits["params"]:
                        raise ValueError("params_bound")
                    self.charge(size=json_cost(key, self.limits)[1] + 2)
                    result[key] = self.value(value)
        validate_params(result)
        return result


def json_cost(value, limits, depth=1):
    if depth > limits["json_depth"]:
        raise ValueError("json_depth")
    if type(value) is dict:
        if len(value) > limits["object_keys"]:
            raise ValueError("object_keys")
        costs = [json_cost(item, limits, depth + 1) for pair in value.items() for item in pair]
        return 1 + sum(n for n, _ in costs), 2 + max(0, len(value) - 1) + len(value) + sum(b for _, b in costs)
    if type(value) is list or type(value) is tuple:
        costs = [json_cost(item, limits, depth + 1) for item in value]
        return 1 + sum(n for n, _ in costs), 2 + max(0, len(value) - 1) + sum(b for _, b in costs)
    if type(value) is str:
        text(value, limits["text_bytes"])
        size = 2
        for char in value:
            point = ord(char)
            size += 2 if char in '\\"\b\f\n\r\t' else 6 if point < 32 or point >= 127 and point <= 65535 else 12 if point > 65535 else 1
        return 1, size
    if type(value) is int or type(value) is bool or value is None:
        if type(value) is int and len(str(value).lstrip("-")) > limits["json_int_digits"]:
            raise ValueError("json_integer_digits")
        return 1, len(str(value).lower())
    raise ValueError("impure_event")


def exception_detail(err, limits):
    if type(err) is not tuple or len(err) != 3:
        raise ValueError("exception_tuple")
    cls, exc, trace = err
    if not any(cls is allowed for allowed in (AssertionError, RuntimeError, ValueError, TypeError, Exception)) or type(exc) is not cls:
        raise ValueError("unsupported_exception")
    args = exc.args
    if type(args) is not tuple or len(args) > 1 or args and type(args[0]) is not str:
        raise ValueError("unsupported_exception_args")
    message = text(args[0] if args else "", limits["text_bytes"])
    lines, total = [], 0
    while trace is not None:
        if len(lines) >= limits["owner_frames"]:
            raise ValueError("traceback_frames")
        code = trace.tb_frame.f_code
        filename = text(code.co_filename, limits["long_text_bytes"])
        name = text(code.co_name, limits["long_text_bytes"])
        size = len(filename) * 4 + len(name) * 4 + 32
        if total + size > limits["text_bytes"]:
            raise ValueError("traceback_bytes")
        lines.append(f"{filename}:{trace.tb_lineno}:{name}")
        total += size
        trace = trace.tb_next
    return dict(exception_type="builtins." + cls.__name__, message=message,
                traceback=text("\n".join(lines), limits["text_bytes"]))
