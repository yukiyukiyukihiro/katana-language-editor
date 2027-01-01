"""24 independently inventoried negative A child checks and positive interface checks."""

import unittest
from types import SimpleNamespace

from d2_native.app_contract import grant, parse, parse_grant
from d2_native.case_lease import validate_app_child, validate_session_directory
from d2_native.app_unit_support import SHA, TOKEN, child
from d2_native.native_cases import APP_ID
from d2_native.source import packed


class NativeAppTests(unittest.TestCase):
    def rejects(self, path, value):
        record = child()
        target = record
        for key in path[:-1]:
            target = target[key]
        target[path[-1]] = value
        with self.assertRaises(ValueError):
            parse(packed(record), SHA, 123, 2, TOKEN)

    def test_positive_child(self):
        value = child()
        self.assertEqual(parse(packed(value), SHA, 123, 2, TOKEN), value)

    def test_native_child_mode_and_session_identity(self):
        child_info = SimpleNamespace(st_mode=0o100600, st_nlink=1, st_uid=3000, st_size=10)
        directory_info = SimpleNamespace(st_mode=0o40700, st_dev=3, st_ino=9)
        validate_app_child(child_info, 3000)
        validate_session_directory(directory_info, (3, 9))
        for changed in (SimpleNamespace(**{**vars(child_info), "st_mode": 0o100644}),
                        SimpleNamespace(**{**vars(child_info), "st_nlink": 2}),
                        SimpleNamespace(**{**vars(child_info), "st_size": 65537})):
            with self.assertRaises(ValueError):
                validate_app_child(changed, 3000)
        for changed in (SimpleNamespace(**{**vars(directory_info), "st_ino": 10}),
                        SimpleNamespace(**{**vars(directory_info), "st_mode": 0o40755})):
            with self.assertRaises(ValueError):
                validate_session_directory(changed, (3, 9))

    def test_positive_grant(self):
        value = dict(schema="kle.d3.app-native-copy.lock.v1", session_token=TOKEN,
                     checkout_sha=SHA, run_id=123, run_attempt=2, test_id=APP_ID,
                     receipt_path="/synthetic/" + TOKEN + "/frames.json")
        self.assertEqual(grant(value, SHA, 123, 2, TOKEN, "/synthetic"), value)
        with self.assertRaises(ValueError):
            grant(dict(value, receipt_path="/old/frames.json"), SHA, 123, 2, TOKEN, "/synthetic")

    def test_closed_grant_identity(self):
        value = dict(schema="kle.d3.app-native-copy.lock.v1", session_token=TOKEN,
                     checkout_sha=SHA, run_id=123, run_attempt=2, test_id=APP_ID,
                     receipt_path="/synthetic/" + TOKEN + "/frames.json")
        self.assertEqual(parse_grant(packed(value), SHA, 123, 2, TOKEN, "/synthetic"), value)
        for key, other in (("schema", "kle.d2.native-copy.lock.v1"), ("test_id", "other"),
                           ("session_token", "stale"), ("run_id", 124), ("run_attempt", True),
                           ("checkout_sha", "b" * 40), ("extra", 1)):
            with self.assertRaises(ValueError):
                parse_grant(packed(dict(value, **{key: other})), SHA, 123, 2, TOKEN, "/synthetic")
        for raw in (packed(value) + b" " * 8192, packed(value).replace(b'"run_id":123', b'"run_id":123,"run_id":123')):
            with self.assertRaises(ValueError):
                parse_grant(raw, SHA, 123, 2, TOKEN, "/synthetic")

    def test_unknown_schema(self):
        self.rejects(("schema",), "kle.d2.native-copy.frames.v1")

    def test_extra_field(self):
        self.rejects(("extra",), 0)

    def test_missing_field(self):
        value = child()
        del value["summary"]
        with self.assertRaises(ValueError):
            parse(packed(value), SHA, 123, 2, TOKEN)

    def test_duplicate_key(self):
        raw = packed(child()).replace(b'"round_count":34', b'"round_count":34,"round_count":34')
        with self.assertRaises(ValueError):
            parse(raw, SHA, 123, 2, TOKEN)

    def test_nonfinite(self):
        raw = packed(child()).replace(b'"round_count":34', b'"round_count":NaN')
        with self.assertRaises(ValueError):
            parse(raw, SHA, 123, 2, TOKEN)

    def test_oversize(self):
        with self.assertRaises(ValueError):
            parse(packed(child()) + b" " * 65536, SHA, 123, 2, TOKEN)

    def test_wrong_id(self):
        self.rejects(("test_id",), APP_ID + "_other")

    def test_stale_sha(self):
        self.rejects(("checkout_sha",), "b" * 40)

    def test_wrong_run(self):
        self.rejects(("run_id",), 124)

    def test_wrong_attempt(self):
        self.rejects(("run_attempt",), 1)

    def test_stale_token(self):
        self.rejects(("session_token",), "old")

    def test_boolean_round_count(self):
        self.rejects(("round_count",), True)

    def test_missing_round(self):
        self.rejects(("frames",), child()["frames"][:-1])

    def test_round_order(self):
        self.rejects(("frames", 1, "frame_index"), 0)

    def test_full_selection(self):
        self.rejects(("frames", 0, "selection", "text"), "c")

    def test_partial_selection(self):
        self.rejects(("frames", 1, "selection", "anchor"), 0)

    def test_ticket_order(self):
        self.rejects(("frames", 1, "selection_frame"), 1)

    def test_changed_root(self):
        self.rejects(("frames", 1, "copy", "root_identity"), "another")

    def test_changed_binding(self):
        self.rejects(("frames", 1, "copy", "binding_epoch"), 1)

    def test_consumed_false(self):
        self.rejects(("frames", 0, "copy", "consumed_once"), False)

    def test_zero_events(self):
        self.rejects(("frames", 0, "copy", "event_cardinality"), 0)

    def test_consumer_gap(self):
        self.rejects(("frames", 0, "delivery", "delivered_after"), 5)

    def test_sink_regression(self):
        self.rejects(("frames", 1, "delivery", "sink_before"), 0)

    def test_false_checks(self):
        self.rejects(("frames", 0, "checks", "copy_verified"), False)

    def test_nested_types_and_summary(self):
        for path, value in ((("frames", 0, "copy", "passes"), 0),
                            (("frames", 0, "copy", "binding_epoch"), False),
                            (("summary", "pending_samples"), 1),
                            (("summary", "delivered_tail"), 31),
                            (("summary", "rendered_frames"), 101),
                            (("summary", "sink_bytes"), 1)):
            self.rejects(path, value)

    def test_summary_claimed_and_rendered_are_final_ticket_plus_one(self):
        for field in ("claimed_frames", "rendered_frames"):
            value = child()
            value["summary"][field] = value["frames"][-1]["copy"]["ticket"]
            with self.assertRaises(ValueError):
                parse(packed(value), SHA, 123, 2, TOKEN)
