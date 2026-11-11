"""Synthetic parser UNIT mutations, not native or mocked integration evidence."""

import unittest
from copy import deepcopy

from d2_native.app_contract import parse
from d2_native.app_unit_support import SHA, TOKEN, child
from d2_native.source import packed


def nodes(value, path=()):
    yield path, value
    if type(value) is dict:
        for key, item in value.items():
            yield from nodes(item, path + (key,))
    elif type(value) is list:
        for index, item in enumerate(value):
            yield from nodes(item, path + (index,))


class ImageContractTests(unittest.TestCase):
    def reject(self, record):
        with self.assertRaises(ValueError):
            parse(packed(record), SHA, 123, 2, TOKEN)

    def mutate(self, path, value):
        record = child()
        target = record["images"]
        for key in path[:-1]:
            target = target[key]
        target[path[-1]] = value
        self.reject(record)

    def test_positive_vtwo_under_original_byte_limit_preserves_copy(self):
        record = child()
        raw = packed(record)
        self.assertLessEqual(len(raw), 65536)
        self.assertEqual(parse(raw, SHA, 123, 2, TOKEN), record)
        self.assertEqual(record["round_count"], 34)
        self.assertEqual(len(record["frames"]), 34)
        self.assertEqual([row["selection"]["text"] for row in record["frames"]], ["abc", "c"] * 17)

    def test_every_required_image_field_missing(self):
        for path, value in nodes(child()["images"]):
            if type(value) is not dict:
                continue
            for key in value:
                with self.subTest(path=path, missing=key):
                    record = child()
                    target = record["images"]
                    for part in path:
                        target = target[part]
                    del target[key]
                    self.reject(record)

    def test_every_closed_image_object_rejects_extra_fields(self):
        for path, value in nodes(child()["images"]):
            if type(value) is dict:
                with self.subTest(path=path):
                    self.mutate(path + ("unexpected",), 0)

    def test_every_nonnullable_image_value_rejects_null_and_wrong_type(self):
        for path, value in nodes(child()["images"]):
            if not path:
                continue
            wrong = {dict: [], list: {}, str: 1, int: "1", bool: 1, type(None): "not-null"}[type(value)]
            with self.subTest(path=path, mutation="type"):
                self.mutate(path, wrong)
            if value is not None:
                with self.subTest(path=path, mutation="null"):
                    self.mutate(path, None)

    def test_every_image_integer_rejects_bool_negative_float_and_overflow(self):
        for path, value in nodes(child()["images"]):
            if type(value) is int:
                for invalid in (True, False, -1, 1.0, 18446744073709551616):
                    with self.subTest(path=path, value=invalid):
                        self.mutate(path, invalid)

    def test_every_image_boolean_rejects_opposite(self):
        for path, value in nodes(child()["images"]):
            if type(value) is bool:
                with self.subTest(path=path):
                    self.mutate(path, not value)

    def test_old_schema_missing_images_wrong_count_and_order(self):
        for schema in ("kle.d3.app-native-copy.frames.v1", "kle.d3.app-native-copy.frames.v3"):
            record = child()
            record["schema"] = schema
            self.reject(record)
        record = child()
        del record["images"]
        self.reject(record)
        for invalid in (None, [], "images", True):
            record = child()
            record["images"] = invalid
            self.reject(record)
        cases = child()["images"]["cases"]
        for invalid in ([], cases[:2], cases + [deepcopy(cases[0])], list(reversed(cases)), [cases[0]] * 3):
            self.mutate(("cases",), invalid)
        self.mutate(("schema",), "kle.d3.app-native-image.frames.v2")

    def test_duplicate_keys_nonfinite_and_original_size_limit(self):
        raw = packed(child())
        for invalid in (raw.replace(b'"clipboard_verified":true', b'"clipboard_verified":true,"clipboard_verified":true', 1),
                        raw.replace(b'"temporary_count":0', b'"temporary_count":NaN', 1),
                        raw.replace(b'"temporary_count":0', b'"temporary_count":Infinity', 1),
                        raw.replace(b'"temporary_count":0', b'"temporary_count":-Infinity', 1),
                        raw + b" " * 65536):
            with self.assertRaises(ValueError):
                parse(invalid, SHA, 123, 2, TOKEN)

    def test_source_digest_independent_even_if_asset_changed_together(self):
        record = child()
        record["images"]["source_bytes"][0] ^= 1
        record["images"]["cases"][0]["files"]["asset_after"] = record["images"]["source_bytes"].copy()
        self.reject(record)
        for invalid in ([], [0] * 868, child()["images"]["source_bytes"][:-1], [256] * 868):
            self.mutate(("source_bytes",), invalid)

    def test_envelope_identity_stays_exact(self):
        for key, invalid in (("checkout_sha", "b" * 40), ("run_id", 124), ("run_attempt", True),
                             ("session_token", TOKEN + "-old"), ("test_id", "other")):
            record = child()
            record[key] = invalid
            self.reject(record)
