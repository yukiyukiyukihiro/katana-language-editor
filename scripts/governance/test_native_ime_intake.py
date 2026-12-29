"""Unit tests for the release transport's reusable workflow and archive roster."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "testing"))

from native_ime_intake import WORKFLOW, _artifacts, _producer_ref


CHECKOUT = "a" * 40
REPO = "yukiyukiyukihiro/katana-language-editor"


def reference(*, workflow=WORKFLOW, sha=CHECKOUT, path_ref=CHECKOUT):
    return {"path": f"{REPO}/{workflow}@{path_ref}", "sha": sha}


class NativeImeIntakeTests(unittest.TestCase):
    def test_binds_exactly_one_reusable_workflow_to_the_independent_checkout(self):
        _producer_ref({"referenced_workflows": [reference()]}, CHECKOUT)
        for items in ([], [reference(), reference()], [reference(sha="b" * 40)],
                      [reference(path_ref="refs/heads/master")],
                      [reference(workflow=".github/workflows/d2-native-acceptance.yml")],
                      [{**reference(), "path": f"other/repo/{WORKFLOW}@{CHECKOUT}"}]):
            with self.subTest(items=items), self.assertRaises(ValueError):
                _producer_ref({"referenced_workflows": items}, CHECKOUT)

    def test_official_ref_must_match_the_reported_reusable_workflow_ref(self):
        entry = reference(path_ref="main")
        _producer_ref({"referenced_workflows": [{**entry, "ref": "refs/heads/main"}]}, CHECKOUT)
        with self.assertRaisesRegex(ValueError, "ref/path mismatch"):
            _producer_ref({"referenced_workflows": [{**entry, "ref": "refs/heads/other"}]}, CHECKOUT)

    def test_roster_is_complete_and_unique_across_pages(self):
        first = {"total_count": 2, "artifacts": [{"id": 1}]}
        second = {"total_count": 2, "artifacts": [{"id": 2}]}
        self.assertEqual(_artifacts([first, second]), [{"id": 1}, {"id": 2}])
        for pages in ([], [first], [first, first], [first, {**second, "total_count": 1}],
                      [first, {**second, "artifacts": [{"id": True}]}]):
            with self.subTest(pages=pages), self.assertRaises(ValueError):
                _artifacts(pages)


if __name__ == "__main__":
    unittest.main()
