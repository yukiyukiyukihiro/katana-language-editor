import json
import itertools
import sys
import tempfile
import unittest
from pathlib import Path

from workspace_content_oracle_cases import (
    INVALID_LIMITS,
    INVALID_QUERIES,
    LIMITS,
    QUERIES,
    Case,
    cases,
    materialize,
    expected_fixture,
)
from workspace_content_oracle_wire import MAX_USIZE, SCHEMA


class WorkspaceContentOracleCasesTests(unittest.TestCase):
    def test_case_matrix_is_complete_deterministic_and_typed(self):
        generated = cases()
        self.assertIsInstance(generated, tuple)
        self.assertEqual(len(QUERIES), 26)
        self.assertEqual(len(generated), 1040 + 24)
        self.assertEqual(generated, cases())
        self.assertEqual(LIMITS, (0, 1, 3, 50, MAX_USIZE))
        self.assertEqual(MAX_USIZE, 2 * sys.maxsize + 1)

        normal, invalid = generated[:1040], generated[1040:]
        self.assertTrue(all(not case.invalid_regex for case in normal))
        self.assertEqual({case.bits for case in normal}, set(range(8)))
        self.assertEqual({case.query for case in normal}, set(QUERIES))
        self.assertEqual({case.limit for case in normal}, set(LIMITS))
        combinations = [(case.query, case.bits, case.limit) for case in normal]
        self.assertEqual(len(set(combinations)), 1040)
        self.assertEqual(set(combinations), set(itertools.product(QUERIES, range(8), LIMITS)))
        self.assertEqual(len({case.name for case in generated}), 1064)
        self.assertTrue(all(case.invalid_regex for case in invalid))
        self.assertEqual({case.query for case in invalid}, set(INVALID_QUERIES))
        self.assertEqual({case.bits for case in invalid}, {4, 5, 6, 7})
        self.assertEqual({case.limit for case in invalid}, set(INVALID_LIMITS))

    def test_materialized_fixture_bytes_and_explicit_candidates(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            before = expected_fixture()
            candidates = materialize(root)
            self.assertEqual(tuple(candidates), before.candidate_files)
            self.assertEqual(candidates[:3], [
                "00-missing.md", "01-invalid.md", "02-directory.md",
            ])
            self.assertEqual(candidates[4], "z.md")
            self.assertEqual(candidates[-1], "z.md")
            self.assertEqual(candidates.count("z.md"), 2)
            self.assertIn("02-ignored.txt", candidates)
            self.assertIn("00-missing.md", candidates)
            self.assertIn("01-invalid.md", candidates)
            self.assertIn("02-directory.md", candidates)
            self.assertNotIn("unlisted.md", candidates)
            self.assertTrue((root / "unlisted.md").is_file())
            self.assertTrue((root / "02-directory.md").is_dir())
            self.assertTrue(all((root / name).is_dir()
                                for name in before.expected_directory_names))
            self.assertFalse((root / "00-missing.md").exists())
            for relative, expected in before.expected_file_bytes.items():
                self.assertEqual((root / relative).read_bytes(), expected, relative)
            self.assertEqual((root / "01-invalid.md").read_bytes(), b"needle\xff\xfe\n")

    def test_request_is_strict_json_with_boolean_flags(self):
        sample = Case("sample", "日本語", 5, MAX_USIZE, True)
        request = sample.request(Path("/owned/root"), ("a.md", "a.md"))
        self.assertEqual(set(request), {
            "schema", "root", "query", "case_sensitive", "whole_word",
            "regex", "limit", "candidate_files",
        })
        self.assertEqual(request["schema"], SCHEMA)
        self.assertIs(request["case_sensitive"], True)
        self.assertIs(request["whole_word"], False)
        self.assertIs(request["regex"], True)
        self.assertNotIn("invalid_regex", request)
        self.assertEqual(request["candidate_files"], ["a.md", "a.md"])
        decoded = json.loads(json.dumps(request, ensure_ascii=False))
        self.assertEqual(decoded, request)
        self.assertTrue(all(type(decoded[key]) is bool for key in (
            "case_sensitive", "whole_word", "regex")))


if __name__ == "__main__":
    unittest.main()
