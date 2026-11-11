"""Typed-value and event-field contract tests for the passive event codec."""

import hashlib
import unittest

from runner_platform.common import InventoryError
from runner_platform.event_codec import decode_events
from runner_platform.event_limits import PARAMS, TEXT_BYTES
from test_runner_platform_event_codec import encode, envelope, subtest


class EventCodecValueTests(unittest.TestCase):
    def test_param_count_and_typed_item_bounds(self):
        params = {f"p{i}": {"type": "none"} for i in range(PARAMS)}
        decoded = decode_events(encode(envelope([subtest(params)])))
        self.assertEqual(len(decoded["events"][0]["params"]), PARAMS)
        params["overflow"] = {"type": "none"}
        with self.assertRaises(InventoryError):
            decode_events(encode(envelope([subtest(params)])))
        self._test_items_bound()

    def _test_items_bound(self):
        typed = {"values": {"type": "list", "items": [{"type": "none"}] * 256}}
        decoded = decode_events(encode(envelope([subtest(typed)])))
        self.assertEqual(len(decoded["events"][0]["params"]["values"]["items"]), 256)
        typed["values"]["items"].append({"type": "none"})
        with self.assertRaises(InventoryError):
            decode_events(encode(envelope([subtest(typed)])))

    def test_identifier_parameter_and_value_text_exact_bounds(self):
        key = "a" * 4096
        params = {key: {"type": "str", "value": "x" * TEXT_BYTES}}
        decode_events(encode(envelope([subtest(params)])))
        params[key]["value"] += "x"
        with self.assertRaises(InventoryError):
            decode_events(encode(envelope([subtest(params)])))
        self._test_detail_text_bound()

    def _test_detail_text_bound(self):
        detail = {"exception_type": "E" * 4096, "message": "m" * TEXT_BYTES,
                  "traceback": "t" * TEXT_BYTES}
        outcome = {"seq": 0, "kind": "outcome",
                   "source_id": "scripts/testing/test_runner_platform_event_codec.py::C.test_x",
                   "outcome": "failure", "detail": detail}
        decode_events(encode(envelope([outcome])))
        outcome["detail"]["traceback"] += "t"
        with self.assertRaises(InventoryError):
            decode_events(encode(envelope([outcome])))

    def test_unhashable_enum_inputs_are_digest_bearing_inventory_errors(self):
        values = [envelope([{"seq": 0, "kind": [], "reason": "finished"}]),
                  envelope([{"seq": 0, "kind": "end", "reason": []}]),
                  envelope([subtest({"x": {"type": [], "value": 1}})])]
        for value in values:
            raw = encode(value)
            with self.subTest(raw=raw[:80]), self.assertRaises(InventoryError) as error:
                decode_events(raw)
            self.assertIn(hashlib.sha256(raw).hexdigest(), str(error.exception))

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

    def test_empty_strings_and_typed_tags(self):
        accepted = subtest({"text": {"type": "str", "value": ""}, "blob": {"type": "bytes", "value": ""}})
        decode_events(encode(envelope([accepted])))
        invalid = ({"type": "none", "value": None}, {"type": "object", "items": []})
        for typed in invalid:
            with self.subTest(typed=typed), self.assertRaises(InventoryError):
                decode_events(encode(envelope([subtest({"x": typed})])))
        self._test_each_typed_tag()

    def _test_each_typed_tag(self):
        values = {"none": {"type": "none"}, "bool": {"type": "bool", "value": False},
                  "int": {"type": "int", "value": "0"}, "str": {"type": "str", "value": ""},
                  "bytes": {"type": "bytes", "value": "00"},
                  "float": {"type": "float", "value": "0x1.0000000000000p+0"},
                  "list": {"type": "list", "items": []}, "tuple": {"type": "tuple", "items": []},
                  "dict": {"type": "dict", "items": []}}
        values.update({f"float_{index}": {"type": "float", "value": tag}
                       for index, tag in enumerate(("nan", "+inf", "-inf"))})
        decode_events(encode(envelope([subtest(values)])))

    def test_duplicate_typed_dict_keys_and_all_event_enums(self):
        duplicate = {"type": "dict", "items": [
            {"key": {"type": "str", "value": "k"}, "value": {"type": "none"}},
            {"key": {"type": "str", "value": "k"}, "value": {"type": "none"}}]}
        with self.assertRaises(InventoryError):
            decode_events(encode(envelope([subtest({"x": duplicate})])))
        self._test_event_enums()

    def _test_event_enums(self):
        events = [{"seq": 0, "kind": "end", "reason": reason}
                  for reason in ("finished", "cancelled", "timeout", "producer_error")]
        events += self._valid_outcomes() + self._valid_subtests() + self._valid_harnesses()
        self.assertEqual(len(decode_events(encode(envelope(events)))["events"]), len(events))
        for event in ([{"seq": 0, "kind": "end", "reason": "other"}],
                      [{"seq": 0, "kind": "harness", "scope": [], "owner": "r", "outcome": "error",
                        "detail": {"exception_type": "E", "message": "", "traceback": ""}}]):
            with self.assertRaises(InventoryError):
                decode_events(encode(envelope(event)))

    def _valid_outcomes(self):
        source = "scripts/testing/test_runner_platform_event_codec.py::C.test_x"
        outcomes = {"pass": {}, "unexpected_success": {}, "skip": {"reason": "skip"}}
        failure = {"exception_type": "E", "message": "m", "traceback": "t"}
        outcomes.update({"failure": failure, "error": failure, "expected_failure": failure})
        return [{"seq": i, "kind": "outcome", "source_id": source,
                 "outcome": outcome, "detail": detail} for i, (outcome, detail) in enumerate(outcomes.items())]

    def _valid_harnesses(self):
        events = []
        for scope in ("module", "class", "runner"):
            events.extend(self._harness_scope_events(scope, len(events)))
        return events

    def _harness_scope_events(self, scope, seq):
        return [{"seq": seq, "kind": "harness", "scope": scope, "owner": scope,
                 "outcome": "skip", "detail": {"reason": "skip"}},
                {"seq": seq + 1, "kind": "harness", "scope": scope, "owner": scope,
                 "outcome": "error", "detail": {"exception_type": "E", "message": "", "traceback": ""}}]

    def _valid_subtests(self):
        outcomes = {"pass": {}, "skip": {"reason": "skip"}}
        failure = {"exception_type": "E", "message": "m", "traceback": "t"}
        outcomes.update({"failure": failure, "error": failure})
        events = []
        for outcome, detail in outcomes.items():
            event = subtest()
            event.update({"seq": len(events), "outcome": outcome, "detail": detail})
            events.append(event)
        return events


if __name__ == "__main__":
    unittest.main()
