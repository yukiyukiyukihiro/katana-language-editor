"""Closed wire shapes for native test event envelopes."""

import re

from .event_limits import EVENTS, LONG_TEXT_BYTES, TEXT_BYTES
from .common import valid_id
from .event_values import _text, validate_params

_HASH = re.compile(r"[0-9a-f]{64}\Z")
_ENVELOPE = {"schema_version", "kind", "host_os", "python", "source_digest",
             "inventory_digest", "policy_digest", "plan_digest", "collection_digest", "events"}
_FIELDS = {"start": {"seq", "kind", "source_id"}, "stop": {"seq", "kind", "source_id"},
           "outcome": {"seq", "kind", "source_id", "outcome", "detail"},
           "subtest": {"seq", "kind", "source_id", "callsite", "context_hash", "params", "outcome", "detail"},
           "harness": {"seq", "kind", "scope", "owner", "outcome", "detail"},
           "end": {"seq", "kind", "reason"}}
_OUTCOMES = {"pass", "failure", "error", "skip", "expected_failure", "unexpected_success"}


def _detail(outcome, detail):
    if not isinstance(detail, dict):
        raise ValueError("detail must be object")
    expected = {"pass": set(), "unexpected_success": set(), "skip": {"reason"}}
    if outcome in expected:
        if set(detail) != expected[outcome]:
            raise ValueError("invalid detail shape")
        if "reason" in detail:
            _text(detail["reason"], TEXT_BYTES, "reason")
        return
    if set(detail) != {"exception_type", "message", "traceback"}:
        raise ValueError("invalid exception detail shape")
    _text(detail["exception_type"], LONG_TEXT_BYTES, "exception_type", nonempty=True)
    for key in ("message", "traceback"):
        _text(detail[key], TEXT_BYTES, key)


def validate_envelope(value):
    if not isinstance(value, dict) or set(value) != _ENVELOPE:
        raise ValueError("invalid envelope fields")
    if type(value["schema_version"]) is not int or value["schema_version"] != 1:
        raise ValueError("invalid schema_version")
    if value["kind"] != "native_test_events":
        raise ValueError("invalid envelope kind")
    if value["host_os"] not in {"linux", "macos", "windows"}:
        raise ValueError("invalid host_os")
    _text(value["python"], LONG_TEXT_BYTES, "python", nonempty=True)
    for key in ("source_digest", "inventory_digest", "policy_digest", "plan_digest", "collection_digest"):
        if not isinstance(value[key], str) or not _HASH.fullmatch(value[key]):
            raise ValueError(f"invalid {key}")
    events = value["events"]
    if not isinstance(events, list) or len(events) > EVENTS:
        raise ValueError("invalid events")
    for event in events:
        _event(event)
    return value


def _event(event):
    if not isinstance(event, dict) or event.get("kind") not in _FIELDS:
        raise ValueError("invalid event kind/object")
    kind = event["kind"]
    if set(event) != _FIELDS[kind] or type(event.get("seq")) is not int or event["seq"] < 0:
        raise ValueError("invalid event shape/sequence type")
    if kind in {"start", "stop", "outcome", "subtest"}:
        _text(event["source_id"], LONG_TEXT_BYTES, "source_id", nonempty=True)
        if not valid_id(event["source_id"]):
            raise ValueError("invalid source_id syntax")
    if kind == "outcome":
        if event["outcome"] not in _OUTCOMES:
            raise ValueError("invalid outcome")
        _detail(event["outcome"], event["detail"])
    elif kind == "subtest":
        if event["outcome"] not in {"pass", "failure", "error", "skip"}:
            raise ValueError("invalid subtest outcome")
        _text(event["callsite"], LONG_TEXT_BYTES, "callsite", nonempty=True)
        if not isinstance(event["context_hash"], str) or not _HASH.fullmatch(event["context_hash"]):
            raise ValueError("invalid context_hash")
        validate_params(event["params"])
        _detail(event["outcome"], event["detail"])
    elif kind == "harness":
        if event["outcome"] not in {"error", "skip"} or event["scope"] not in {"module", "class", "runner"}:
            raise ValueError("invalid harness event")
        _text(event["owner"], LONG_TEXT_BYTES, "owner", nonempty=True)
        _detail(event["outcome"], event["detail"])
    elif kind == "end" and event["reason"] not in {"finished", "cancelled", "timeout", "producer_error"}:
        raise ValueError("invalid end reason")
