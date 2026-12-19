"""Exact same-repository reusable-workflow shape regressions."""

import copy
import unittest

from .contract import REPO
from .github_metadata import (
    RELEASE_GENERATION_PATH, RELEASE_IME_PATH, REUSABLE_PATH, reusable_identity, validate_run,
)


CANDIDATE = "a" * 40
SOURCE_CLOSURE = ".github/workflows/source-closure.yml"


def reference(path, path_ref="main", sha=CANDIDATE, ref=None):
    return {"path": REPO + "/" + path + "@" + path_ref, "sha": sha,
            "ref": path_ref if ref is None else ref}


def run(references):
    return {"referenced_workflows": references}


def workflow_run(references, path, event):
    return dict(id=123, run_attempt=2, head_sha="b" * 40, repository={"full_name": REPO},
                path=path, workflow_id=7, event=event, referenced_workflows=references,
                status="in_progress", conclusion=None)


def assert_reusable_identity(case, value, ref, sha):
    case.assertEqual(value, dict(reusable_path=REUSABLE_PATH, reusable_ref=ref, reusable_sha=sha))


class ReusableWorkflowReferenceTests(unittest.TestCase):
    def test_native_only_retains_independent_reusable_workflow_pin(self):
        references = [reference(REUSABLE_PATH, sha="d" * 40, ref="refs/heads/main")]
        identity = reusable_identity(
            run(references),
            ".github/workflows/test-and-build.yml", "refs/pull/16/merge", CANDIDATE,
        )
        assert_reusable_identity(self, identity, "refs/heads/main", "d" * 40)
        actual = validate_run(workflow_run(references, ".github/workflows/test-and-build.yml", "pull_request"),
                              123, 2, CANDIDATE, "pull_request", "refs/pull/16/merge")
        assert_reusable_identity(self, {key: actual[key] for key in identity}, "refs/heads/main", "d" * 40)

    def test_release_accepts_old_two_and_current_explicit_three_shape(self):
        old = [reference(REUSABLE_PATH), reference(SOURCE_CLOSURE)]
        current = old + [reference(RELEASE_GENERATION_PATH)]
        for references in (old, current):
            with self.subTest(reference_count=len(references)):
                identity = reusable_identity(run(references), ".github/workflows/release.yml", "main", CANDIDATE)
                assert_reusable_identity(self, identity, "main", CANDIDATE)
                actual = validate_run(workflow_run(references, ".github/workflows/release.yml", "workflow_dispatch"),
                                      123, 2, CANDIDATE, "workflow_dispatch", "refs/heads/master")
                assert_reusable_identity(self, {key: actual[key] for key in identity}, "main", CANDIDATE)

    def test_legacy_release_shapes_keep_distinct_source_pins(self):
        native = reference(REUSABLE_PATH, sha="d" * 40)
        for references in ([native], [native, reference(SOURCE_CLOSURE, sha="f" * 40)]):
            with self.subTest(reference_count=len(references)):
                identity = reusable_identity(run(references), ".github/workflows/release.yml",
                                             "main", CANDIDATE)
                assert_reusable_identity(self, identity, "main", "d" * 40)
                actual = validate_run(workflow_run(references, ".github/workflows/release.yml",
                                                   "workflow_dispatch"), 123, 2, CANDIDATE,
                                      "workflow_dispatch", "refs/heads/main")
                assert_reusable_identity(self, {key: actual[key] for key in identity},
                                         "main", "d" * 40)

    def test_current_three_shape_requires_candidate_pin_on_every_reference(self):
        valid = [reference(REUSABLE_PATH), reference(SOURCE_CLOSURE),
                 reference(RELEASE_GENERATION_PATH)]
        for index in range(len(valid)):
            mismatched = copy.deepcopy(valid)
            mismatched[index]["sha"] = "b" * 40
            with self.subTest(index=index), self.assertRaises(ValueError):
                reusable_identity(run(mismatched), ".github/workflows/release.yml",
                                  "main", CANDIDATE)

    def test_release_rejects_extra_duplicate_foreign_ref_and_candidate_mismatch(self):
        valid = [reference(REUSABLE_PATH), reference(SOURCE_CLOSURE), reference(RELEASE_GENERATION_PATH)]
        cases = []
        duplicate = copy.deepcopy(valid)
        duplicate.append(reference(REUSABLE_PATH))
        cases.append(duplicate)
        cases.append(valid + [reference(".github/workflows/unapproved.yml")])
        foreign = copy.deepcopy(valid)
        foreign[0]["path"] = "other/repo/" + REUSABLE_PATH + "@main"
        cases.append(foreign)
        mismatched = copy.deepcopy(valid)
        mismatched[0]["sha"] = "b" * 40
        cases.append(mismatched)
        mismatched_auxiliary = copy.deepcopy(valid)
        mismatched_auxiliary[1]["sha"] = "b" * 40
        cases.append(mismatched_auxiliary)
        mismatched_ref = copy.deepcopy(valid)
        mismatched_ref[2]["ref"] = "refs/heads/other"
        cases.append(mismatched_ref)
        for references in cases:
            with self.subTest(references=references), self.assertRaises(ValueError):
                reusable_identity(run(references), ".github/workflows/release.yml", "main", CANDIDATE)

    def test_release_requires_pinned_ime_reference_in_current_shape(self):
        release = ".github/workflows/release.yml"
        historical = [reference(REUSABLE_PATH), reference(SOURCE_CLOSURE), reference(RELEASE_GENERATION_PATH)]
        ime = reference(RELEASE_IME_PATH)
        exact = historical + [ime]
        actual = validate_run(workflow_run(exact, release, "workflow_dispatch"),
                              123, 2, CANDIDATE, "workflow_dispatch", "refs/heads/master")
        self.assertEqual(actual["reusable_sha"], CANDIDATE)
        for references in (historical[:2] + [ime], exact + [ime],
                           historical + [reference(RELEASE_IME_PATH, sha="b" * 40)],
                           historical + [reference(RELEASE_IME_PATH, ref="refs/heads/other")]):
            with self.assertRaises(ValueError):
                reusable_identity(run(references), release, "main", CANDIDATE)


if __name__ == "__main__":
    unittest.main()
