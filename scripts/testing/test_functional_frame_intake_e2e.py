"""Structural driver units only; these fixtures are not editor execution evidence."""

import copy
import json
import os
from pathlib import Path
import tempfile
import unittest

from functional_frame_intake_e2e import (
    STAGES, expected_state, same_document_path, stage_id, verify_artifacts, verify_settled_host,
)


class FunctionalFrameDriverTests(unittest.TestCase):
    def test_path_spelling_does_not_replace_file_identity(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            wanted = root / "document.md"
            wanted.write_text("same text", encoding="utf-8")
            other = root / "other.md"
            other.write_text("same text", encoding="utf-8")
            self.assertTrue(same_document_path(str(root) + "/./document.md", str(wanted)))
            self.assertFalse(same_document_path(str(other), str(wanted)))
            self.assertFalse(same_document_path("document.md", str(wanted)))
            self.assertFalse(same_document_path(True, str(wanted)))
            self.assertFalse(same_document_path("bad\0path", str(wanted)))
            outside = root / "other-directory"
            outside.mkdir()
            alias = outside / "document.md"
            os.link(wanted, alias)
            self.assertFalse(same_document_path(str(alias), str(wanted)))

    def test_settled_state_requires_exact_numeric_types(self):
        expected = expected_state("original", Path("/workspace"))
        valid = observed_state(expected)
        verify_settled_host({"before": valid, "after": valid}, expected)
        for field, wrong in (("document_revision", True), ("undo_len", False),
                             ("selection_focus", 22.0), ("read_only", 0)):
            with self.subTest(field=field):
                actual = observed_state(expected)
                actual[field] = wrong
                with self.assertRaises(ValueError):
                    verify_settled_host({"before": actual, "after": actual}, expected)

    def test_settled_state_rejects_extra_missing_and_nonobject_values(self):
        expected = expected_state("commit", Path("/workspace"))
        valid = observed_state(expected)
        verify_settled_host({"before": valid, "after": valid}, expected)
        missing = dict(valid)
        del missing["text"]
        for case, actual in (("missing-text", missing),
                             ("extra-field", {**valid, "passing": True}),
                             ("none", None), ("list", []), ("bool", True)):
            with self.subTest(case=case):
                with self.assertRaises(ValueError):
                    verify_settled_host({"before": actual, "after": actual}, expected)
        with self.assertRaises(ValueError):
            verify_settled_host([], expected)

    def test_frame_ids_cannot_escape_the_media_directory(self):
        for value in (None, 1, "", ".", "..", "../other", "a/b", "a\\b", "C:other", "a\0b"):
            with self.subTest(value=value):
                with self.assertRaises(ValueError):
                    stage_id(value)
        self.assertEqual(stage_id("frame-001"), "frame-001")

    def test_binding_epoch_requires_nonnegative_integer_and_equal_boundaries(self):
        expected = expected_state("original", Path("/workspace"))
        valid = observed_state(expected)
        verify_settled_host({"before": valid, "after": valid}, expected)
        for value in (True, -1, 1.0, None):
            with self.subTest(value=value):
                invalid = {**valid, "binding_epoch": value}
                with self.assertRaisesRegex(ValueError, "state mismatch"):
                    verify_settled_host({"before": invalid, "after": invalid}, expected)
        with self.assertRaisesRegex(ValueError, "binding epoch mismatch"):
            verify_settled_host({"before": valid, "after": {**valid, "binding_epoch": 2}}, expected)
        missing = dict(valid)
        del missing["binding_epoch"]
        with self.assertRaisesRegex(ValueError, "state mismatch"):
            verify_settled_host({"before": missing, "after": missing}, expected)

    def test_nested_search_types_are_exact(self):
        expected = expected_state("original", Path("/workspace"))
        expected["search"]["matches"] = [{"start": 1, "end": 4}]
        expected["search"]["active_index"] = 0
        valid = observed_state(expected)
        verify_settled_host({"before": valid, "after": valid}, expected)
        for field, value in (("visible", 0), ("regex", 0), ("active_index", False),
                             ("matches", [{"start": True, "end": 4}])):
            with self.subTest(field=field):
                actual = observed_state(expected)
                actual["search"][field] = value
                with self.assertRaisesRegex(ValueError, "state mismatch"):
                    verify_settled_host({"before": actual, "after": actual}, expected)

    def test_old_forwarding_schema_is_rejected_before_state(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            write_structural_fixture(root)
            verify_artifacts(root, root / "workspace")
            path = root / "original-input.forwarding.json"
            record = json.loads(path.read_text(encoding="utf-8"))
            record["schema"] = "kle.functional-frame-forwarding.v1"
            write_json(path, record)
            with self.assertRaisesRegex(ValueError, "forwarding schema mismatch"):
                verify_artifacts(root, root / "workspace")

    def test_transition_input_preimage_is_not_required_to_equal_settled_state(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            write_structural_fixture(root)
            verify_artifacts(root, root / "workspace")

    def test_wrong_settled_body_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            write_structural_fixture(root)
            verify_artifacts(root, root / "workspace")
            path = root / "commit-settled.forwarding.json"
            record = json.loads(path.read_text(encoding="utf-8"))
            record["host"]["after"]["text"] = "not the expected result"
            write_json(path, record)
            with self.assertRaises(ValueError):
                verify_artifacts(root, root / "workspace")


def write_structural_fixture(root):
    pairs = []
    workspace = root / "workspace"
    for stage in STAGES:
        input_id, settled_id = f"{stage}-input", f"{stage}-settled"
        pairs.append({"semantic_stage": stage, "input_stage": input_id,
                      "settled_stage": settled_id, "dimensions": [1, 1]})
        state = observed_state(expected_state(stage, workspace))
        write_json(root / f"{input_id}.forwarding.json", {
            "schema": "kle.functional-frame-forwarding.v2", "stage_id": input_id,
            "host": {"before": {"different_preimage": True}, "after": state},
        })
        write_json(root / f"{settled_id}.forwarding.json", {
            "schema": "kle.functional-frame-forwarding.v2", "stage_id": settled_id,
            "host": {"before": state, "after": state},
        })
    write_json(root / "functional-stage-index.json", {
        "schema": "kle.functional-stage-index.v1", "input_origin": "synthetic_raw_input",
        "stage_pairs": pairs,
    })


def observed_state(expected):
    return {**copy.deepcopy(expected), "binding_epoch": 1}


def write_json(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False), encoding="utf-8")


if __name__ == "__main__":
    unittest.main()
