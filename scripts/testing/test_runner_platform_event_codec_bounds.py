"""Real-limit boundary and malformed-input tests for the event codec."""

import hashlib
import unittest

from runner_platform.common import InventoryError
from runner_platform.event_codec import _object, _nodes, _preflight_depth, decode_events
from runner_platform.event_limits import EVENTS, JSON_DEPTH, JSON_NODES, OBJECT_KEYS, RAW_BYTES, TEXT_BYTES
from test_runner_platform_event_codec import encode, envelope, subtest, typed_list


class EventCodecBoundsTests(unittest.TestCase):
    def test_invalid_input_does_not_invoke_buffer_protocol(self):
        calls = []

        class InvalidBuffer:
            def __buffer__(self, flags):
                calls.append(flags)
                raise RuntimeError("invalid input buffer must not run")

        with self.assertRaises(InventoryError):
            decode_events(InvalidBuffer())
        self.assertEqual(calls, [])

    def test_bytes_subclass_digest_does_not_invoke_callbacks(self):
        raw = encode(envelope())
        calls = []

        class InvalidBytes(bytes):
            def __bytes__(self):
                calls.append("bytes")
                raise RuntimeError("bytes override must not run")

            def __buffer__(self, flags):
                calls.append("buffer")
                raise RuntimeError("buffer override must not run")

        with self.assertRaises(InventoryError) as error:
            decode_events(InvalidBytes(raw))
        self.assertIn(hashlib.sha256(raw).hexdigest(), str(error.exception))
        self.assertEqual(calls, [])

    def test_raw_bytes_type_and_exact_size_boundary(self):
        raw = encode(envelope())
        exact = raw + b" " * (RAW_BYTES - len(raw))
        self.assertEqual(decode_events(exact)["events"], [])
        with self.assertRaises(InventoryError):
            decode_events(exact + b" ")
        class BytesSubclass(bytes):
            pass

        for invalid in (bytearray(raw), memoryview(raw), BytesSubclass(raw)):
            with self.assertRaises(InventoryError) as error:
                decode_events(invalid)
            self.assertIn(hashlib.sha256(raw).hexdigest(), str(error.exception))

    def test_json_depth_exact_limit_and_overflow(self):
        _preflight_depth("[" * JSON_DEPTH + "0" + "]" * JSON_DEPTH)
        with self.assertRaises(ValueError):
            _preflight_depth("[" * (JSON_DEPTH + 1) + "0" + "]" * (JSON_DEPTH + 1))

    def test_node_count_includes_containers_keys_and_values(self):
        self.assertEqual(_nodes({"k": [0]}), 4)
        self.assertEqual(_nodes(list(range(JSON_NODES - 1))), JSON_NODES)

    def test_decoded_node_limit_exact_and_overflow(self):
        exact = envelope()
        exact["extra"] = [0] * (JSON_NODES - 23)
        with self.assertRaises(InventoryError) as shape_error:
            decode_events(encode(exact))
        self.assertNotIn("JSON node limit", str(shape_error.exception))
        too_many = envelope()
        too_many["extra"] = [0] * (JSON_NODES - 22)
        with self.assertRaises(InventoryError) as node_error:
            decode_events(encode(too_many))
        self.assertIn("JSON node limit", str(node_error.exception))

    def test_object_key_limit_exact_and_overflow(self):
        _object([(f"k{i}", None) for i in range(OBJECT_KEYS)])
        with self.assertRaises(ValueError):
            _object([(f"k{i}", None) for i in range(OBJECT_KEYS + 1)])

    def test_event_count_exact_limit_and_overflow(self):
        events = [{"seq": i, "kind": "end", "reason": "finished"} for i in range(EVENTS)]
        self.assertEqual(len(decode_events(encode(envelope(events)))["events"]), EVENTS)
        events.append({"seq": EVENTS, "kind": "end", "reason": "finished"})
        with self.assertRaises(InventoryError):
            decode_events(encode(envelope(events)))

    def test_typed_depth_root_is_one(self):
        self.assertEqual(decode_events(encode(envelope([subtest({"x": typed_list(8)})])))['events'][0]['kind'], "subtest")
        with self.assertRaises(InventoryError):
            decode_events(encode(envelope([subtest({"x": typed_list(9)})])))

    def test_bytes_and_float_strings_obey_value_bound(self):
        accepted = {"blob": {"type": "bytes", "value": "ab" * (TEXT_BYTES // 2)}}
        decode_events(encode(envelope([subtest(accepted)])))
        over_bytes = {"blob": {"type": "bytes", "value": "ab" * (TEXT_BYTES // 2 + 1)}}
        over_float = {"number": {"type": "float", "value": "nan" + " " * TEXT_BYTES}}
        for params in (over_bytes, over_float):
            with self.subTest(kind=next(iter(params.values()))["type"]), self.assertRaises(InventoryError):
                decode_events(encode(envelope([subtest(params)])))

    def test_identifier_text_bounds_and_nonempty_contract(self):
        exact = envelope()
        exact["python"] = "p" * 4096
        self.assertEqual(decode_events(encode(exact))["python"], "p" * 4096)
        for value in (dict(envelope(), python=""), dict(envelope(), python="p" * 4097)):
            with self.subTest(field=value["python"][:4]), self.assertRaises(InventoryError):
                decode_events(encode(value))
        prefix = "scripts/testing/test_runner_platform_event_codec.py::C.test_"
        source = prefix + "x" * (4096 - len(prefix))
        event = {"seq": 0, "kind": "start", "source_id": source}
        decode_events(encode(envelope([event])))
        event["source_id"] += "x"
        with self.assertRaises(InventoryError):
            decode_events(encode(envelope([event])))

    def test_required_callsite_owner_exception_type_are_nonempty(self):
        bad = subtest() | {"callsite": ""}
        harness = {"seq": 0, "kind": "harness", "scope": "runner", "owner": "",
                   "outcome": "error", "detail": {"exception_type": "E", "message": "", "traceback": ""}}
        empty_exception = dict(harness, owner="runner", detail={"exception_type": "", "message": "", "traceback": ""})
        for event in (bad, harness, empty_exception):
            with self.subTest(kind=event["kind"]), self.assertRaises(InventoryError):
                decode_events(encode(envelope([event])))

    def test_callsite_and_owner_exact_text_limit(self):
        event = subtest() | {"callsite": "c" * 4096}
        decode_events(encode(envelope([event])))
        harness = {"seq": 0, "kind": "harness", "scope": "runner", "owner": "o" * 4096,
                   "outcome": "error", "detail": {"exception_type": "E", "message": "", "traceback": ""}}
        decode_events(encode(envelope([harness])))

if __name__ == "__main__":
    unittest.main()
