"""Comparison/fixture UNIT tests, not execution of the product binaries."""

import copy
import os
import tempfile
import unittest
from pathlib import Path

from workspace_content_oracle_cases import Case, expected_fixture, materialize
from workspace_content_oracle_comparison import compare_responses, verify_fixture


def responses():
    hit = dict(relative_path="a.MD", line_index=0, start_byte=0, end_byte=6, snippet="needle")
    reference = dict(status="ok", hits=[hit], unreadable=[])
    consumer = dict(status="ok", hits=[copy.deepcopy(hit)], unreadable=[
        dict(relative_path="00-missing.md", error_kind="NotFound"),
        dict(relative_path="01-invalid.md", error_kind="InvalidData"),
        dict(relative_path="02-directory.md", error_kind="IsADirectory"),
    ])
    return reference, consumer


class ComparisonTests(unittest.TestCase):
    def test_compares_exact_ranges_snippets_and_order_not_just_hit_counts(self):
        case = Case("unit", "needle", 0, 50)
        reference, consumer = responses()
        compare_responses(case, reference, consumer)
        for key, value in (("relative_path", "z.md"), ("line_index", 1),
                           ("start_byte", 1), ("end_byte", 5), ("snippet", "different")):
            changed = copy.deepcopy(consumer)
            changed["hits"][0][key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                compare_responses(case, reference, changed)
        reference["hits"].append(dict(reference["hits"][0], line_index=1))
        consumer["hits"] = list(reversed(copy.deepcopy(reference["hits"])))
        with self.assertRaises(ValueError):
            compare_responses(case, reference, consumer)

    def test_does_not_normalize_or_deduplicate_matching_duplicate_results(self):
        reference, consumer = responses()
        reference["hits"] *= 2
        consumer["hits"] *= 2
        compare_responses(Case("unit", "needle", 0, 50), reference, consumer)
        consumer["hits"].pop()
        with self.assertRaises(ValueError):
            compare_responses(Case("unit", "needle", 0, 50), reference, consumer)

    def test_checks_missing_utf8_and_directory_diagnostics_independently(self):
        reference, consumer = responses()
        for action in ("missing", "reorder", "wrong-kind"):
            changed = copy.deepcopy(consumer)
            if action == "missing":
                changed["unreadable"].pop()
            elif action == "reorder":
                changed["unreadable"].reverse()
            else:
                changed["unreadable"][0]["error_kind"] = "PermissionDenied"
            with self.subTest(action=action), self.assertRaises(ValueError):
                compare_responses(Case("unit", "needle", 0, 50), reference, changed)

    def test_empty_and_zero_queries_expect_no_read_diagnostics(self):
        for case in (Case("empty", "", 0, 50), Case("zero", "needle", 0, 0)):
            reference, consumer = responses()
            reference["hits"], consumer["hits"], consumer["unreadable"] = [], [], []
            compare_responses(case, reference, consumer)
            consumer["unreadable"] = [dict(relative_path="00-missing.md", error_kind="NotFound")]
            with self.subTest(case=case), self.assertRaises(ValueError):
                compare_responses(case, reference, consumer)

    def test_invalid_regex_is_typed_not_a_successful_empty_search(self):
        case = Case("invalid", "[", 4, 0, True)
        reference = dict(status="ok", hits=[], unreadable=[])
        consumer = dict(status="invalid_regex", hits=[], unreadable=[])
        compare_responses(case, reference, consumer)
        consumer["status"] = "ok"
        with self.assertRaises(ValueError):
            compare_responses(case, reference, consumer)

    def test_checks_real_fixture_files_and_directory_mutations(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            materialize(root)
            expected = expected_fixture()
            verify_fixture(root, expected)
            path = root / "z.md"
            path.write_bytes(b"changed")
            with self.assertRaisesRegex(ValueError, "files"):
                verify_fixture(root, expected)
            path.write_bytes(expected.expected_file_bytes["z.md"])
            extra = root / "extra"
            extra.mkdir()
            with self.assertRaisesRegex(ValueError, "directories"):
                verify_fixture(root, expected)

    def test_rejects_a_real_fixture_symlink_even_when_target_bytes_match(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            materialize(root)
            (root / "unexpected-link").symlink_to(root / "z.md")
            with self.assertRaisesRegex(ValueError, "symbolic link"):
                verify_fixture(root, expected_fixture())

    @unittest.skipUnless(hasattr(os, "mkfifo"), "POSIX FIFO fixture")
    def test_rejects_unexpected_fifo_without_blocking_on_a_reader(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            materialize(root)
            os.mkfifo(root / "unexpected-fifo")
            with self.assertRaisesRegex(ValueError, "non-regular"):
                verify_fixture(root, expected_fixture())


if __name__ == "__main__":
    unittest.main()
