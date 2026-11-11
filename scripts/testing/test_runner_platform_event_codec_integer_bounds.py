"""Real JSON integer token bounds independent of interpreter digit limits."""

import hashlib
import sys
import unittest

from runner_platform.common import InventoryError
from runner_platform.event_codec import decode_events
from runner_platform.event_limits import JSON_INT_DIGITS
from test_runner_platform_event_codec import encode, envelope, subtest


def integer_wire(token, field="seq"):
    value = envelope([{"seq": "TOKEN", "kind": "end", "reason": "finished"}])
    if field == "schema_version":
        value["schema_version"] = "TOKEN"
        value["events"][0]["seq"] = 0
    return encode(value).replace(b'"TOKEN"', token.encode("ascii"))


class EventCodecIntegerBoundsTests(unittest.TestCase):
    def test_positive_256_digit_sequence_preserves_exact_type_and_order(self):
        token = "9" * 256
        decoded = decode_events(integer_wire(token))
        sequence = decoded["events"][0]["seq"]
        self.assertIs(type(sequence), int)
        self.assertEqual(sequence, int(token))
        decoded["events"].append({"seq": 0, "kind": "end", "reason": "timeout"})
        self.assertEqual(decode_events(encode(decoded)), decoded)

    def test_negative_256_digit_token_reaches_nonnegative_sequence_check(self):
        raw = integer_wire("-" + "9" * 256)
        with self.assertRaises(InventoryError) as error:
            decode_events(raw)
        self.assertIn("invalid event shape/sequence type", str(error.exception))
        self.assertNotIn("JSON integer digit limit", str(error.exception))
        self.assertIn(hashlib.sha256(raw).hexdigest(), str(error.exception))

    def test_257_and_4301_digit_signed_tokens_rejected_before_conversion(self):
        for sign in ("", "-"):
            for digits in (257, 4301):
                raw = integer_wire(sign + "9" * digits)
                with self.subTest(sign=sign, digits=digits), self.assertRaises(InventoryError) as error:
                    decode_events(raw)
                self.assertIn("JSON integer digit limit exceeded", str(error.exception))
                self.assertNotIn("integer string conversion", str(error.exception))
                self.assertIn(hashlib.sha256(raw).hexdigest(), str(error.exception))

    def test_schema_version_tokens_share_bound_but_typed_int_strings_do_not(self):
        for sign in ("", "-"):
            raw = integer_wire(sign + "9" * 256, "schema_version")
            with self.assertRaises(InventoryError) as error:
                decode_events(raw)
            self.assertIn("invalid schema_version", str(error.exception))
            raw = integer_wire(sign + "9" * 257, "schema_version")
            with self.assertRaises(InventoryError) as error:
                decode_events(raw)
            self.assertIn("JSON integer digit limit exceeded", str(error.exception))
            event = subtest({"value": {"type": "int", "value": sign + "9" * 4096}})
            self.assertEqual(decode_events(encode(envelope([event])))["events"][0], event)

    def test_wire_bound_is_below_interpreter_minimum_without_setting_changes(self):
        before = sys.get_int_max_str_digits()
        self.assertEqual(JSON_INT_DIGITS, 256)
        self.assertLess(JSON_INT_DIGITS, sys.int_info.str_digits_check_threshold)
        decode_events(integer_wire("9" * 256))
        with self.assertRaises(InventoryError):
            decode_events(integer_wire("9" * 4301))
        self.assertEqual(sys.get_int_max_str_digits(), before)


if __name__ == "__main__":
    unittest.main()
