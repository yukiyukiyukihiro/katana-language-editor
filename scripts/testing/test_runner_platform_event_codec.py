"""Focused structural tests for the passive native event codec."""

import hashlib
import json
import unittest

from runner_platform.common import InventoryError
from runner_platform.event_codec import decode_events


def envelope(events=None):
    return {"schema_version": 1, "kind": "native_test_events", "host_os": "linux",
            "python": "3.13", "source_digest": "a" * 64, "inventory_digest": "b" * 64,
            "policy_digest": "c" * 64, "plan_digest": "d" * 64,
            "collection_digest": "e" * 64, "events": events or []}


def encode(value):
    return json.dumps(value, separators=(",", ":")).encode()


def subtest(params=None):
    return {"seq": 0, "kind": "subtest",
            "source_id": "scripts/testing/test_runner_platform_event_codec.py::EventCodecTests.test_x",
            "callsite": "C.test_x", "context_hash": "f" * 64, "params": params or {},
            "outcome": "pass", "detail": {}}


def typed_list(depth):
    value = {"type": "none"}
    for _ in range(depth - 1):
        value = {"type": "list", "items": [value]}
    return value


class EventCodecTests(unittest.TestCase):
    def test_structural_envelope_is_returned_unmodified(self):
        raw = encode(envelope([{"seq": 0, "kind": "end", "reason": "finished"}]))
        decoded = decode_events(raw)
        self.assertEqual(decoded, json.loads(raw))
        self.assertEqual(decoded["events"][0]["reason"], "finished")

    def test_duplicate_keys_rejected_with_raw_digest(self):
        raw = b'{"a":1,"a":2}'
        with self.assertRaises(InventoryError) as error:
            decode_events(raw)
        self.assertIn(hashlib.sha256(raw).hexdigest(), str(error.exception))

    def test_invalid_utf8_and_nonfinite_overflow_rejected(self):
        for raw in (b"\xff", encode(envelope())[:-1] + b',"extra":1e999}'):
            with self.subTest(raw=raw[:12]), self.assertRaises(InventoryError):
                decode_events(raw)

    def test_exact_sequence_type_and_closed_shape(self):
        for event in ({"seq": True, "kind": "end", "reason": "finished"},
                      {"seq": 0, "kind": "end", "reason": "finished", "extra": 0}):
            with self.subTest(event=event), self.assertRaises(InventoryError):
                decode_events(encode(envelope([event])))

    def test_sequence_semantics_are_left_to_audit(self):
        events = [{"seq": 9, "kind": "end", "reason": "finished"},
                  {"seq": 2, "kind": "end", "reason": "timeout"}]
        self.assertEqual(decode_events(encode(envelope(events)))["events"], events)
        for seq in (True, -1, 1.0):
            event = {"seq": seq, "kind": "end", "reason": "finished"}
            with self.subTest(seq=seq), self.assertRaises(InventoryError):
                decode_events(encode(envelope([event])))

    def test_source_id_is_syntax_checked_without_inventory_membership(self):
        source_id = "scripts/testing/test_runner_platform_event_codec.py::EventCodecTests.test_x"
        event = {"seq": 40, "kind": "start", "source_id": source_id}
        self.assertEqual(decode_events(encode(envelope([event])))['events'][0], event)
        event["source_id"] = "not-an-inventory-id"
        with self.assertRaises(InventoryError):
            decode_events(encode(envelope([event])))

    def test_typed_values_require_canonical_exact_types(self):
        base = {"seq": 0, "kind": "subtest", "source_id": "scripts/testing/test_runner_platform_event_codec.py::EventCodecTests.test_x", "callsite": "C.test_x",
                "context_hash": "f" * 64, "params": {"value": {"type": "bool", "value": True}},
                "outcome": "pass", "detail": {}}
        self.assertEqual(decode_events(encode(envelope([base])))['events'][0]['params'], base['params'])
        for bad in ({"type": "bool", "value": 1}, {"type": "int", "value": "01"},
                    {"type": "bytes", "value": "AB"}, {"type": "float", "value": "0x1.0p+0"}):
            event = dict(base, params={"value": bad})
            with self.subTest(bad=bad), self.assertRaises(InventoryError):
                decode_events(encode(envelope([event])))

    def test_typed_int_digit_limit_excludes_sign(self):
        base = {"seq": 3, "kind": "subtest", "source_id": "scripts/testing/test_runner_platform_event_codec.py::EventCodecTests.test_x",
                "callsite": "C.test_x", "context_hash": "f" * 64, "params": {}, "outcome": "pass", "detail": {}}
        for sign in ("", "-"):
            for digits, valid in (("1" * 4096, True), ("1" * 4097, False)):
                event = dict(base, params={"number": {"type": "int", "value": sign + digits}})
                with self.subTest(sign=sign, length=len(digits)):
                    if valid:
                        self.assertEqual(decode_events(encode(envelope([event])))['events'][0], event)
                    else:
                        with self.assertRaises(InventoryError):
                            decode_events(encode(envelope([event])))

    def test_float_overflow_is_inventory_error_with_digest(self):
        event = subtest({"number": {"type": "float", "value": "0x1p+9999999"}})
        raw = encode(envelope([event]))
        with self.assertRaises(InventoryError) as error:
            decode_events(raw)
        self.assertIn(hashlib.sha256(raw).hexdigest(), str(error.exception))

if __name__ == "__main__":
    unittest.main()
