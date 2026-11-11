import json
import unittest

from workspace_content_oracle_wire import MAX_USIZE, SCHEMA, validate_response


def wire(**changes):
    value = {
        "schema": SCHEMA, "role": "reference", "status": "ok",
        "hits": [{"relative_path": "a.txt", "line_index": 0,
                  "start_byte": 9, "end_byte": 15, "snippet": "日本語⭐️"}],
        "unreadable": [],
    }
    value.update(changes)
    return json.dumps(value, ensure_ascii=False).encode("utf-8")


class WorkspaceWireTests(unittest.TestCase):
    def test_valid_unicode_byte_range_and_preserves_order_duplicates(self):
        raw = wire(hits=[
            {"relative_path": "a.txt", "line_index": 1, "start_byte": 9,
             "end_byte": 15, "snippet": "日本語⭐️"},
            {"relative_path": "a.txt", "line_index": 0, "start_byte": 9,
             "end_byte": 15, "snippet": "日本語⭐️"},
            {"relative_path": "a.txt", "line_index": 0, "start_byte": 9,
             "end_byte": 15, "snippet": "日本語⭐️"},
        ])
        result = validate_response(raw, "reference", ["a.txt"], 3)
        self.assertEqual(result, json.loads(raw))

    def test_valid_consumer_statuses(self):
        self.assertEqual(validate_response(wire(role="consumer"), "consumer",
                                           ["a.txt"], 1)["status"], "ok")
        self.assertEqual(validate_response(wire(role="consumer", status="invalid_regex",
                                                hits=[]), "consumer", ["a.txt"], 0)["status"],
                         "invalid_regex")

    def test_rejects_structural_json_errors(self):
        valid = wire().decode()
        cases = [valid[:-1] + ', "extra": 1}', valid.replace('"hits":', '"other": 1, "hits":'),
                 valid.replace(', "unreadable": []', ''),
                 valid.replace('"status": "ok"', '"status": NaN'), b"\xff",
                 valid + " {}", "[" * 2000 + "0" + "]" * 2000]
        duplicate = b'{"schema":"kle.workspace-content-comparison.v1","schema":"x"}'
        for raw in cases + [duplicate]:
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                validate_response(raw, "reference", ["a.txt"], 10)

    def test_rejects_field_and_value_contract_violations(self):
        changes = [
            {"schema": "wrong"}, {"role": "consumer"}, {"status": "invalid_regex"},
            {"hits": {}}, {"unreadable": {}},
            {"hits": [{"relative_path": "a.txt", "line_index": True,
                       "start_byte": 0, "end_byte": 0, "snippet": ""}]},
            {"hits": [{"relative_path": "a.txt", "line_index": 0,
                       "start_byte": 0, "end_byte": 0, "snippet": "", "extra": 1}]},
            {"hits": [{"relative_path": "a.txt", "line_index": 0,
                       "start_byte": 1, "end_byte": 2, "snippet": "é"}]},
            {"hits": [{"relative_path": "a.txt", "line_index": 0,
                       "start_byte": 0, "end_byte": 3, "snippet": "é"}]},
            {"hits": [{"relative_path": "../a.txt", "line_index": 0,
                       "start_byte": 0, "end_byte": 0, "snippet": ""}]},
        ]
        for change in changes:
            with self.subTest(change=change), self.assertRaises(ValueError):
                validate_response(wire(**change), "reference", ["a.txt"], 5)

    def test_rejects_unreadable_and_role_status_violations(self):
        item = {"relative_path": "a.txt", "error_kind": "NotFound"}
        with self.assertRaises(ValueError):
            validate_response(wire(unreadable=[item]), "reference", ["a.txt"], 1)
        for kind in ("", "Not Found", "Érror", "Error1"):
            with self.subTest(kind=kind), self.assertRaises(ValueError):
                validate_response(wire(role="consumer", hits=[],
                                       unreadable=[{"relative_path": "a.txt", "error_kind": kind}]),
                                  "consumer", ["a.txt"], 1)
        with self.assertRaises(ValueError):
            validate_response(wire(role="consumer", status="invalid_regex"),
                              "consumer", ["a.txt"], 1)

    def test_rejects_unsafe_or_unlisted_paths_and_limits(self):
        for path in ("", "/a.txt", "a//b", "a/./b", "a/../b", "a\\b", "C:a",
                     "a\0.md", "a\n.md", "a\x7f.md"):
            bad = wire(hits=[{"relative_path": path, "line_index": 0,
                              "start_byte": 0, "end_byte": 0, "snippet": ""}])
            with self.subTest(path=path), self.assertRaises(ValueError):
                validate_response(bad, "reference", [path], 1)
        with self.assertRaises(ValueError):
            validate_response(wire(), "reference", ["elsewhere"], 1)
        with self.assertRaises(ValueError):
            validate_response(wire(), "reference", ["a.txt"], 0)
        with self.assertRaises(ValueError):
            validate_response(b" " * (8 * 1024 * 1024 + 1), "reference", [], 0)

    def test_rejects_each_non_integer_offset_and_unpaired_surrogate(self):
        for key in ("line_index", "start_byte", "end_byte"):
            for value in (True, False, -1, 1.0, None, "0", 2 ** 100):
                response = json.loads(wire())
                response["hits"][0][key] = value
                raw = json.dumps(response).encode()
                with self.subTest(key=key, value=value), self.assertRaises(ValueError):
                    validate_response(raw, "reference", ["a.txt"], 1)
        response = json.loads(wire())
        response["hits"][0]["snippet"] = "\ud800"
        with self.assertRaises(ValueError):
            validate_response(json.dumps(response).encode(), "reference", ["a.txt"], 1)

    def test_accepts_native_usize_max_instead_of_confusing_it_with_isize_max(self):
        response = json.loads(wire())
        response["hits"][0]["line_index"] = MAX_USIZE
        result = validate_response(json.dumps(response).encode(), "reference", ["a.txt"], MAX_USIZE)
        self.assertEqual(result["hits"][0]["line_index"], MAX_USIZE)
        with self.assertRaises(ValueError):
            validate_response(wire(), "reference", ["a.txt"], MAX_USIZE + 1)


if __name__ == "__main__":
    unittest.main()
