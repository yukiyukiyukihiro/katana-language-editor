import hashlib
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import host_effect_github as producer
from host_effect_github_fixture import (
    ProducerFixture, RUN_ID, ATTEMPT, SHA, ARTIFACT_ID,
    JOB, OLD_FORMATS, CURRENT_FORMATS, zip_bytes, HOST_EFFECT,
    PROVENANCE, MARKER, run, job, format_job,
    artifact, upload_log, _aggregate_result, invalid_format_jobs,
)


class ProducerAuthenticationTests(ProducerFixture, unittest.TestCase):
    def test_returns_run_bound_artifact_after_log_id_and_zip_digest_verification(self):
        mocks = self.configured()
        with mocks[0], mocks[1], mocks[2]:
            result = producer.verify(RUN_ID, ATTEMPT, SHA, "linux")
        self.assertEqual(result["artifact_id"], ARTIFACT_ID)
        self.assertEqual(result["artifact_digest"], artifact()["digest"])
        self.assertEqual(result["files"], {"host-effect.json": b"authenticated record"})
        self.assertEqual(result["archive_format"], producer.LEGACY_FORMAT)
        self._check_selected_archive_format()
        env = dict(GITHUB_ACTIONS="true", GITHUB_REPOSITORY=producer.REPO, GITHUB_SHA=SHA,
                   GITHUB_RUN_ID=str(RUN_ID), GITHUB_RUN_ATTEMPT=str(ATTEMPT),
                   KLE_HOST_EFFECT_PROFILE="linux")
        fake_result = producer.subprocess.CompletedProcess(["git", "rev-parse", "HEAD"], 0, SHA + "\n")
        with tempfile.TemporaryDirectory() as directory:
            artifact_path = Path(directory, "host-effect.json")
            artifact_path.write_bytes(HOST_EFFECT)
            with patch.dict(producer.os.environ, env, clear=True), \
                    patch.object(producer.subprocess, "run", return_value=fake_result):
                self.assertEqual(producer.producer_marker("/checkout", artifact_path), MARKER)
            artifact_path.write_bytes(HOST_EFFECT + b"x")
            with patch.dict(producer.os.environ, env, clear=True), \
                    patch.object(producer.subprocess, "run", return_value=fake_result):
                self.assertNotEqual(producer.producer_marker("/checkout", artifact_path), MARKER)

    def test_accepts_historic_legacy_pair_and_all_current_selections(self):
        ungroup = producer.UNGROUP_FORMAT
        self.assertEqual(ungroup, "tab-ungroup-v1")
        self.assertEqual(producer.FORMAT_STEPS[ungroup], "Select tab ungroup diagnostic archive")
        transfer = producer.TRANSFER_FORMAT
        self.assertEqual(transfer, "tab-transfer-v1")
        self.assertEqual(producer.FORMAT_STEPS[transfer], "Select tab transfer diagnostic archive")
        position = producer.POSITION_FORMAT
        self.assertEqual(position, "tab-position-reorder-v1")
        self.assertEqual(producer.FORMAT_STEPS[position],
                         "Select tab position reorder diagnostic archive")
        current = CURRENT_FORMATS
        for formats, selected in ((OLD_FORMATS, producer.LEGACY_FORMAT),
                                  *((current, selected) for selected in current)):
            raw = zip_bytes(document=selected == producer.DOCUMENT_FORMAT)
            metadata = artifact(digest="sha256:" + hashlib.sha256(raw).hexdigest(), size_in_bytes=len(raw))
            mocks = self.configured(jobs=[format_job(formats, selected)], archive=raw, artifacts=[metadata])
            with self.subTest(historic=formats == OLD_FORMATS, selected=selected), mocks[0], mocks[1], mocks[2]:
                self.assertEqual(producer.verify(RUN_ID, ATTEMPT, SHA, "linux")["archive_format"], selected)

    def test_rejects_inexact_current_set_and_invalid_capture(self):
        invalid = invalid_format_jobs()
        for label, selected_job in invalid.items():
            mocks = self.configured(jobs=[selected_job])
            with self.subTest(label=label), mocks[0], mocks[1], mocks[2], self.assertRaises(ValueError):
                producer.verify(RUN_ID, ATTEMPT, SHA, "linux")

    def test_ungroup_rejects_collapse_document_supplement(self):
        raw = zip_bytes(document=True)
        metadata = artifact(digest="sha256:" + hashlib.sha256(raw).hexdigest(), size_in_bytes=len(raw))
        selected = format_job(CURRENT_FORMATS, producer.UNGROUP_FORMAT)
        mocks = self.configured(jobs=[selected], archive=raw, artifacts=[metadata])
        with mocks[0], mocks[1], mocks[2], self.assertRaisesRegex(ValueError, "selected diagnostic format"):
            producer.verify(RUN_ID, ATTEMPT, SHA, "linux")

    def test_rejects_wrong_run_attempt_candidate_or_workflow(self):
        for overrides in ({"run_attempt": 1}, {"head_sha": "b" * 40},
                          {"path": ".github/workflows/test-and-build.yml"},
                          {"head_repository": {"full_name": "fork/katana-language-editor"}},
                          {"event": "pull_request"},
                          {"conclusion": "failure"}):
            mocks = self.configured(runs=run(**overrides))
            with mocks[0], mocks[1], mocks[2], self.assertRaises(ValueError):
                producer.verify(RUN_ID, ATTEMPT, SHA, "linux")

    def test_rejects_wrong_job_step_order_duplicates_and_profile(self):
        bad_jobs = [
            [job(), job()],
            [job(labels=["self-hosted", "ubuntu-latest"])],
            [job(runner_group_name="Not GitHub Actions")],
            [job(steps=list(reversed(job()["steps"])))],
            [job(steps=job()["steps"] + [job()["steps"][0]])],
        ]
        for jobs in bad_jobs:
            mocks = self.configured(jobs=jobs)
            with mocks[0], mocks[1], mocks[2], self.assertRaises(ValueError):
                producer.verify(RUN_ID, ATTEMPT, SHA, "linux")

    def test_rejects_missing_or_ambiguous_upload_proof(self):
        bad_marker = upload_log().replace(b"Verify host effect", b"Capture host effect", 1)
        duplicate = upload_log().replace(MARKER.encode(), (MARKER + "\n" + JOB +
            "\tVerify host effect\t2026-11-11T00:00:00Z " + MARKER).encode())
        late = upload_log().replace((JOB + "\tVerify host effect\t2026-11-11T00:00:00Z " + MARKER + "\n").encode(), b"")
        for log in (b"", upload_log() + upload_log(), upload_log(step="Capture host effect"),
                    bad_marker, duplicate, late):
            mocks = self.configured(log=log)
            with mocks[0], mocks[1], mocks[2], self.assertRaises(ValueError):
                producer.verify(RUN_ID, ATTEMPT, SHA, "linux")

        for forged in (MARKER.replace(SHA, "b" * 40),
                       MARKER.replace(PROVENANCE["host_effect_sha256"], "0" * 64),
                       MARKER.replace(f'"run_id":{RUN_ID}', '"run_id":true')):
            mocks = self.configured(log=upload_log().replace(MARKER.encode(), forged.encode()))
            with mocks[0], mocks[1], mocks[2], self.assertRaises(ValueError):
                producer.verify(RUN_ID, ATTEMPT, SHA, "linux")

    def test_rejects_mismatched_or_duplicate_artifact(self):
        candidates = [[artifact(id=ARTIFACT_ID + 1)], [artifact(), artifact()],
                      [artifact(name=f"kle-host-effect-{RUN_ID}-1-linux")],
                      [artifact(workflow_run={"id": RUN_ID + 1, "head_sha": SHA})]]
        for artifacts in candidates:
            mocks = self.configured(artifacts=artifacts)
            with mocks[0], mocks[1], mocks[2], self.assertRaises(ValueError):
                producer.verify(RUN_ID, ATTEMPT, SHA, "linux")

    def test_rejects_bad_zip_digest_and_unknown_profile(self):
        mocks = self.configured(archive=b"tampered")
        with mocks[0], mocks[1], mocks[2], self.assertRaises(ValueError):
            producer.verify(RUN_ID, ATTEMPT, SHA, "linux")
        with self.assertRaises(ValueError):
            producer.verify(RUN_ID, ATTEMPT, SHA, "unknown")

    def test_verify_all_returns_all_fixed_profiles(self):
        calls = []
        def verify(run_id, attempt, candidate_sha, profile):
            calls.append(profile)
            return _aggregate_result(profile, run_id=run_id, attempt=attempt,
                                     candidate_sha=candidate_sha)
        with patch.object(producer, "verify", side_effect=verify):
            results = producer.verify_all(RUN_ID, ATTEMPT, SHA)
        self.assertEqual(calls, list(producer.RUNNERS))
        self.assertEqual(list(results), list(producer.RUNNERS))
        self.assertEqual([results[profile]["runner_profile"] for profile in producer.RUNNERS],
                         list(producer.RUNNERS))

    def test_verify_all_rejects_missing_or_substituted_identity(self):
        def missing(run_id, attempt, candidate_sha, profile):
            if profile == "macos":
                raise ValueError("missing hosted evidence")
            return _aggregate_result(profile)
        with patch.object(producer, "verify", side_effect=missing), self.assertRaises(ValueError):
            producer.verify_all(RUN_ID, ATTEMPT, SHA)

        for field, value in (("run_id", RUN_ID + 1), ("run_attempt", ATTEMPT + 1),
                             ("candidate_sha", "b" * 40), ("runner_profile", "windows")):
            def substituted(run_id, attempt, candidate_sha, profile, *, field=field, value=value):
                key = "attempt" if field == "run_attempt" else field
                return _aggregate_result(profile, **{key: value})
            with patch.object(producer, "verify", side_effect=substituted), \
                    self.assertRaises(ValueError):
                producer.verify_all(RUN_ID, ATTEMPT, SHA)

    def test_verify_all_rejects_duplicate_job_or_artifact_ids(self):
        for field in ("job_id", "artifact_id"):
            def duplicated(run_id, attempt, candidate_sha, profile, *, field=field):
                return _aggregate_result(profile, **{field: 22 if field == "job_id" else ARTIFACT_ID})
            with patch.object(producer, "verify", side_effect=duplicated), \
                    self.assertRaises(ValueError):
                producer.verify_all(RUN_ID, ATTEMPT, SHA)

if __name__ == "__main__":
    unittest.main()
