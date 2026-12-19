"""Pure contract units. No substitute for real source, hosted jobs or capture."""

import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import kle_host_workflow_inputs as inputs
import kle_host_workflow_mapping as mapping
import kle_host_workflow_producer as producer
import kle_host_workflow_reviewed as reviewed


def selector_payload(case):
    if case == "duplicate-key":
        return b'{"expected_leaf_id":"x","expected_leaf_id":"y"}'
    if case == "noncanonical-fingerprint":
        return b'{"expected_leaf_id":"x","expected_source_candidate_fingerprint":"x"}'
    return json.dumps(dict(expected_leaf_id="unrelated",
                           expected_source_candidate_fingerprint="sha256:" + "0" * 64))


def listing_payload(case, listing):
    return {"missing-test": "0 tests, 0 benchmarks",
            "benchmark-only": f"{producer.COLLAPSE_TEST}: benchmark",
            "duplicate-listing": listing + listing,
            "two-tests": listing.replace("1 test,", "2 tests,")}[case]


class CanonicalInputTests(unittest.TestCase):
    def test_only_the_four_inputs_reach_rust(self):
        root = Path("reviewed")
        args = inputs.input_args(root)
        self.assertEqual(args[::2], ["--input", "--source-closure", "--branches", "--mapping"])
        self.assertEqual([Path(path).name for path in args[1::2]], [
            "leaf-manifest.json", "source-closure.json", "branch-catalog.json",
            "generic-interaction-mapping.json",
        ])
        self.assert_review_staging_failure()

    def assert_review_staging_failure(self):
        with tempfile.TemporaryDirectory() as directory:
            collection = Path(directory) / "source-collection"
            review = Path(directory) / "mapping-review"
            collection.mkdir()
            for name in inputs.REVIEWED_MEMBERS - {inputs.MAPPING_NAME}:
                (collection / name).write_bytes(b"nonempty source unit fixture")
            with patch.object(inputs, "closure", side_effect=ValueError("mapping rejected")) as validate:
                with self.assertRaisesRegex(ValueError, "mapping rejected"):
                    mapping.stage_review(collection, review, b"checked mapping")
                validate.assert_called_once_with("validate-total-mapping", *inputs.input_args(review))
            self.assertFalse(review.exists())
            with patch.object(inputs, "closure", return_value=None):
                mapping.stage_review(collection, review, b"previous validated mapping")
            existing = review / inputs.MAPPING_NAME
            self.assertEqual({member.name for member in review.iterdir()}, inputs.REVIEWED_MEMBERS)
            with self.assertRaises(FileExistsError):
                mapping.stage_review(collection, review, b"replacement")
            self.assertEqual(existing.read_bytes(), b"previous validated mapping")

    def test_mapping_hash_uses_exact_checked_in_bytes(self):
        checked = b"opaque byte string for the digest unit\n"
        members = dict.fromkeys(inputs.REVIEWED_MEMBERS, checked)
        inputs.validate_reviewed_files(members, checked)
        with self.assertRaisesRegex(ValueError, "mapping SHA-256"):
            inputs.validate_reviewed_files(members, checked.rstrip())
        with self.assertRaisesRegex(ValueError, "member set"):
            inputs.validate_reviewed_files({**members, "other.json": checked}, checked)
        del members["branch-catalog.json"]
        with self.assertRaisesRegex(ValueError, "member set"):
            inputs.validate_reviewed_files(members, checked)
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / inputs.MAPPING_NAME
            with self.assertRaisesRegex(ValueError, "invalid working mapping"):
                mapping.verified_mapping(path, checked)
            path.write_bytes(checked)
            verified = mapping.verified_mapping(path, checked)
            path.write_bytes(checked.rstrip())
            self.assertEqual(verified, checked)
            with self.assertRaisesRegex(ValueError, "differs from HEAD"):
                mapping.verified_mapping(path, checked)

    def test_selector_rejects_noncanonical_and_unrelated_identity_fields(self):
        for case in ("duplicate-key", "noncanonical-fingerprint", "unrelated-leaf"):
            with self.subTest(case=case), self.assertRaises(ValueError):
                inputs.parse_selection(selector_payload(case))
        with self.assertRaisesRegex(ValueError, "exactly three"):
            inputs.require_agreement(["identity", "identity"])
        with self.assertRaisesRegex(ValueError, "disagree"):
            inputs.require_agreement(["identity", "other", "identity"])


class ProducerCommandTests(unittest.TestCase):
    def test_exact_collapse_listing_only(self):
        listing = f"{producer.COLLAPSE_TEST}: test\n\n1 test, 0 benchmarks\n"
        producer.require_one_test(listing)
        for case in ("missing-test", "benchmark-only", "duplicate-listing", "two-tests"):
            with self.subTest(case=case), self.assertRaisesRegex(ValueError, "exactly one"):
                producer.require_one_test(listing_payload(case, listing))


class ReviewedReceiptTests(unittest.TestCase):
    def test_upload_is_attributed_to_exact_attempt_job_and_step(self):
        name = "source-closure-reviewed-mapping-123-2"
        row = (f"{reviewed.SOURCE_JOB}\tValidate reviewed source mapping\t2026-11-20T00:00:00Z checked\n"
               f"{reviewed.SOURCE_JOB}\t{reviewed.UPLOAD_STEP}\t2026-11-20T00:00:00Z "
               f"Artifact {name} has been successfully uploaded! Final size is 10 bytes. "
               "Artifact ID is 456\n").encode()
        self.assertEqual(reviewed.uploaded_source_id(row, name), 456)
        with self.assertRaisesRegex(ValueError, "malformed"):
            reviewed.uploaded_source_id(row, name.replace("-2", "-1"))
        with self.assertRaisesRegex(ValueError, "segment|exactly one"):
            reviewed.uploaded_source_id(row + row, name)
        with self.assertRaisesRegex(ValueError, "misplaced"):
            reviewed.uploaded_source_id(row.replace(reviewed.UPLOAD_STEP.encode(), b"other"), name)
        with self.assertRaisesRegex(ValueError, "ambiguous"):
            reviewed.uploaded_source_id(row.replace(reviewed.SOURCE_JOB.encode(), b"other"), name)

    def test_steps_must_be_successful_unique_and_ordered(self):
        names = ("Checkout KLE", "Validate reviewed source mapping", reviewed.UPLOAD_STEP)
        steps = [dict(name=name, status="completed", conclusion="success", number=index)
                 for index, name in enumerate(names, 1)]
        reviewed.verify_steps(steps)
        with self.assertRaisesRegex(ValueError, "order"):
            reviewed.verify_steps(steps[::-1])
        with self.assertRaisesRegex(ValueError, "duplicate"):
            reviewed.verify_steps([*steps, steps[-1]])
        with self.assertRaisesRegex(ValueError, "failed"):
            reviewed.verify_steps([*steps[:-1], {**steps[-1], "conclusion": "failure"}])

    def test_postrun_download_uses_the_shared_bounded_transfer_budget(self):
        artifact = {"id": 456, "digest": "sha256:" + "b" * 64}
        with patch.object(reviewed, "require_success"), \
                patch.object(reviewed, "source_job_id", return_value=7), \
                patch.object(reviewed, "logs", return_value=(b"official log", 0)), \
                patch.object(reviewed, "uploaded_source_id", return_value=456), \
                patch.object(reviewed, "page_items", return_value=[artifact]), \
                patch.object(reviewed, "checked_artifact", return_value=artifact), \
                patch.object(reviewed, "checked_in_mapping", return_value=b"mapping"), \
                patch.object(reviewed, "source_zip", return_value={}) as source_zip, \
                patch.object(reviewed, "api", return_value=b"zip") as api:
            self.assertEqual(reviewed.download_reviewed(123, 2, "a" * 40), {})
        api.assert_called_once_with(f"{reviewed.API}/artifacts/456/zip", binary=True,
                                    max_bytes=reviewed.MAX_TRANSFER_BYTES)
        source_zip.assert_called_once_with(b"zip", artifact["digest"], b"mapping")


if __name__ == "__main__":
    unittest.main()
