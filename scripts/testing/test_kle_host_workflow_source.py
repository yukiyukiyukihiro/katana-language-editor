"""Pure ZIP/authentication-boundary and fail-closed order units, not GitHub IT."""

import io
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch

import kle_host_workflow_inputs as inputs
import kle_host_workflow_producer as producer
import kle_host_workflow_source as source


def opaque_zip(*, extra=None, duplicate=False):
    stream = io.BytesIO()
    with zipfile.ZipFile(stream, "w") as archive:
        for name in sorted(inputs.REVIEWED_MEMBERS):
            archive.writestr(name, b"opaque hash-boundary unit bytes")
        if extra is not None:
            archive.writestr(extra, b"not canonical evidence")
        if duplicate:
            archive.writestr(inputs.MAPPING_NAME, b"opaque hash-boundary unit bytes")
    return stream.getvalue()


class SourceZipBoundaryTests(unittest.TestCase):
    def test_raw_digest_and_exact_members_precede_canonical_consumption(self):
        raw = opaque_zip()
        files = source.source_zip(raw, inputs.digest(raw), b"opaque hash-boundary unit bytes")
        self.assertEqual(set(files), inputs.REVIEWED_MEMBERS)
        with self.assertRaisesRegex(ValueError, "raw ZIP digest"):
            source.source_zip(raw + b"changed", inputs.digest(raw), b"opaque hash-boundary unit bytes")
        with self.assertRaisesRegex(ValueError, "mapping SHA-256"):
            source.source_zip(raw, inputs.digest(raw), b"changed mapping")

    def test_directory_traversal_duplicate_and_extra_zip_members_reject(self):
        for case in ("evidence/", "../leaf-manifest.json", "other.json"):
            with self.subTest(case=case):
                raw = opaque_zip(extra=case)
                with self.assertRaisesRegex(ValueError, "ZIP member"):
                    source.source_zip(raw, inputs.digest(raw), b"opaque hash-boundary unit bytes")
        with self.assertWarns(UserWarning):
            raw = opaque_zip(duplicate=True)
        with self.assertRaisesRegex(ValueError, "ZIP member"):
            source.source_zip(raw, inputs.digest(raw), b"opaque hash-boundary unit bytes")

    def test_metadata_substitutions_reject(self):
        item = dict(id=456, name="source-closure-reviewed-mapping-123-2", expired=False,
                    size_in_bytes=100, workflow_run={"id": 123, "head_sha": "a" * 40},
                    digest="sha256:" + "b" * 64)
        source.checked_metadata(item, 456, 123, "a" * 40, 2, item["digest"])
        for case in ("artifact-id", "attempt", "candidate", "digest"):
            with self.subTest(case=case), self.assertRaises(ValueError):
                check_changed_metadata(item, case)

    def test_transfer_and_expanded_limits_are_distinct(self):
        self.assertEqual(source.MAX_TRANSFER_BYTES, 64 * 1024 * 1024)
        self.assertEqual(source.MAX_EXPANDED_BYTES, 256 * 1024 * 1024)
        self.assertLess(source.MAX_TRANSFER_BYTES, source.MAX_EXPANDED_BYTES)

    def test_expanded_limit_rejects_zip_bomb_before_member_is_returned(self):
        stream = io.BytesIO()
        with zipfile.ZipFile(stream, "w", compression=zipfile.ZIP_DEFLATED) as archive:
            for name in sorted(inputs.REVIEWED_MEMBERS):
                archive.writestr(name, b"x" * 16)
        raw = stream.getvalue()
        self.assertLess(len(raw), source.MAX_TRANSFER_BYTES)
        with patch.object(source, "MAX_EXPANDED_BYTES", 32):
            with self.assertRaisesRegex(ValueError, "expanded size"):
                source.source_zip(raw, inputs.digest(raw), b"opaque hash-boundary unit bytes")
    def test_source_output_identity_failure_never_fetches_zip(self):
        env = dict(GITHUB_ACTIONS="true", GITHUB_REPOSITORY="yukiyukiyukihiro/katana-language-editor",
                   GITHUB_SHA="a" * 40, KLE_SOURCE_CANDIDATE="a" * 40, KLE_SOURCE_RUN_ID="123",
                   KLE_SOURCE_ATTEMPT="2", KLE_SOURCE_ARTIFACT_ID="456",
                   KLE_SOURCE_ARTIFACT_DIGEST="sha256:" + "b" * 64)
        for case in ("KLE_SOURCE_CANDIDATE", "KLE_SOURCE_RUN_ID", "KLE_SOURCE_ATTEMPT",
                     "KLE_SOURCE_ARTIFACT_ID", "KLE_SOURCE_ARTIFACT_DIGEST"):
            with self.subTest(case=case), patch.dict(source.os.environ, {**env, case: ""}, clear=True):
                with patch.object(source, "api") as api, self.assertRaises(ValueError):
                    source.download_from_outputs(123, 2, "a" * 40)
                api.assert_not_called()


def check_changed_metadata(item, case):
    artifact_id = 789 if case == "artifact-id" else 456
    attempt = 1 if case == "attempt" else 2
    candidate = "c" * 40 if case == "candidate" else "a" * 40
    digest = "sha256:" + "d" * 64 if case == "digest" else item["digest"]
    source.checked_metadata(item, artifact_id, 123, candidate, attempt, digest)


class ProducerOrderingTests(unittest.TestCase):
    def test_source_failure_never_creates_host_output_or_captures(self):
        with tempfile.TemporaryDirectory() as temporary:
            workspace = str(Path(temporary).resolve(strict=True))
            with patch.object(producer, "download_from_outputs", side_effect=ValueError("source rejected")):
                with patch.object(producer, "capture") as capture:
                    with self.assertRaisesRegex(ValueError, "source rejected"):
                        producer.execute("capture", "linux", 123, 2, "a" * 40, workspace)
                    capture.assert_not_called()
            self.assertEqual(list(Path(workspace).iterdir()), [])

    def test_selector_failure_never_creates_host_output_or_captures(self):
        with tempfile.TemporaryDirectory() as temporary:
            workspace = str(Path(temporary).resolve(strict=True))
            with patch.object(producer, "prepare_source", return_value=[]):
                with patch.object(producer.inputs, "select", side_effect=ValueError("selector rejected")):
                    with patch.object(producer, "capture") as capture:
                        with self.assertRaisesRegex(ValueError, "selector rejected"):
                            producer.execute("capture", "linux", 123, 2, "a" * 40, workspace)
                        capture.assert_not_called()
            self.assertEqual(list(Path(workspace).iterdir()), [])

    def test_verify_reselect_failure_never_reads_host_bytes(self):
        with patch.object(producer.inputs, "select", side_effect=ValueError("selector rejected")):
            with patch.object(producer.safe, "flat_files") as read_host:
                with self.assertRaisesRegex(ValueError, "selector rejected"):
                    producer.verify(Path("unread"), [], "linux", 123, 2, "a" * 40)
                read_host.assert_not_called()


if __name__ == "__main__":
    unittest.main()
