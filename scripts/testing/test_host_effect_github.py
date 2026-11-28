import hashlib
import io
import json
from pathlib import Path
import tempfile
import unittest
import zipfile
from unittest.mock import patch

import host_effect_github as producer


RUN_ID, ATTEMPT, SHA = 8123, 2, "a" * 40
ARTIFACT_ID = 4567
NAME = f"kle-host-effect-{RUN_ID}-{ATTEMPT}-linux"
JOB = f"{producer.JOB_NAME} (linux)"


def zip_bytes(*, document=False):
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w") as archive:
        archive.writestr("host-effect.json", b"authenticated record")
        if document:
            archive.writestr(producer.DOCUMENT_MEMBER, b"original document evidence")
    return buffer.getvalue()


RAW = zip_bytes()
HOST_EFFECT = b"authenticated record"
PROVENANCE = dict(schema="kle.host-effect.provenance.v1", checkout_sha=SHA, run_id=RUN_ID,
                  run_attempt=ATTEMPT, runner_profile="linux",
                  host_effect_sha256=hashlib.sha256(HOST_EFFECT).hexdigest())
MARKER = producer.PROVENANCE_MARKER + json.dumps(PROVENANCE, sort_keys=True, separators=(",", ":"))


def run(**changes):
    value = dict(id=RUN_ID, run_attempt=ATTEMPT, repository={"full_name": producer.REPO},
                 head_repository={"full_name": producer.REPO}, event="workflow_dispatch",
                 path=producer.WORKFLOW, head_sha=SHA, status="completed", conclusion="success",
                 workflow_id=91)
    value.update(changes)
    return value


def job(**changes):
    steps = [dict(name=name, number=index, status="completed", conclusion="success")
             for index, name in enumerate(producer.STEP_ORDER, 1)]
    value = dict(id=22, name=JOB, run_id=RUN_ID, run_attempt=ATTEMPT,
                 head_sha=SHA, status="completed", conclusion="success", labels=["ubuntu-latest"],
                 runner_group_name="GitHub Actions", steps=steps)
    value.update(changes)
    return value


def artifact(**changes):
    value = dict(id=ARTIFACT_ID, name=NAME, expired=False, size_in_bytes=len(RAW),
                 workflow_run={"id": RUN_ID, "head_sha": SHA},
                 digest="sha256:" + hashlib.sha256(RAW).hexdigest())
    value.update(changes)
    return value


def upload_log(name=NAME, artifact_id=ARTIFACT_ID, step="Upload host effect artifact"):
    return (f"{JOB}\tVerify host effect\t2026-11-11T00:00:00Z {MARKER}\n"
            f"{JOB}\t{step}\t2026-11-11T00:00:01Z Artifact {name} has been successfully uploaded! "
            f"Final size is {len(RAW)} bytes. Artifact ID is {artifact_id}.\n").encode()


def _aggregate_result(profile, *, run_id=RUN_ID, attempt=ATTEMPT, candidate_sha=SHA,
                      runner_profile=None, job_id=None, artifact_id=None):
    index = list(producer.RUNNERS).index(profile)
    return dict(run_id=run_id, run_attempt=attempt, candidate_sha=candidate_sha,
                runner_profile=profile if runner_profile is None else runner_profile,
                job_id=22 + index if job_id is None else job_id,
                artifact_id=ARTIFACT_ID + index if artifact_id is None else artifact_id)


class ProducerAuthenticationTests(unittest.TestCase):
    def configured(self, *, runs=None, jobs=None, artifacts=None, log=None, archive=RAW):
        responses = [run() if runs is None else runs, {"id": 91, "path": producer.WORKFLOW}]
        def api(endpoint, **kwargs):
            if endpoint.endswith("/zip"):
                return archive
            return responses.pop(0)
        pages = [([job()] if jobs is None else jobs),
                 ([artifact()] if artifacts is None else artifacts)]
        def page_items(endpoint, key):
            return pages.pop(0)
        return (patch.object(producer, "api", side_effect=api),
                patch.object(producer, "page_items", side_effect=page_items),
                patch.object(producer, "logs", return_value=(upload_log() if log is None else log, 0)))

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

    def _check_selected_archive_format(self):
        steps = job()["steps"]
        completion = dict(status="completed", number=2)
        selected = [dict(name=producer.FORMAT_STEPS[key], **completion,
                         conclusion="success" if key == producer.DOCUMENT_FORMAT else "skipped")
                    for key in producer.FORMAT_STEPS]
        def with_format(format_steps):
            return job(steps=[dict(item, number=index) for index, item in
                              enumerate([steps[0], *format_steps, *steps[1:]], 1)])
        selected_job = with_format(selected)
        raw = zip_bytes(document=True)
        new = artifact(digest="sha256:" + hashlib.sha256(raw).hexdigest(), size_in_bytes=len(raw))
        mocks = self.configured(jobs=[selected_job], archive=raw, artifacts=[new])
        with mocks[0], mocks[1], mocks[2]:
            result = producer.verify(RUN_ID, ATTEMPT, SHA, "linux")
        self.assertEqual(result["archive_format"], producer.DOCUMENT_FORMAT)
        self.assertEqual(result["files"][producer.DOCUMENT_MEMBER], b"original document evidence")
        mocks = self.configured(jobs=[selected_job])
        with mocks[0], mocks[1], mocks[2], self.assertRaisesRegex(ValueError, "selected diagnostic format"):
            producer.verify(RUN_ID, ATTEMPT, SHA, "linux")
        mocks = self.configured(archive=raw, artifacts=[new])
        with mocks[0], mocks[1], mocks[2], self.assertRaisesRegex(ValueError, "selected diagnostic format"):
            producer.verify(RUN_ID, ATTEMPT, SHA, "linux")
        both = [dict(item, conclusion="success") for item in selected]
        mocks = self.configured(jobs=[with_format(both)])
        with mocks[0], mocks[1], mocks[2], self.assertRaisesRegex(ValueError, "exactly one selected"):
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
