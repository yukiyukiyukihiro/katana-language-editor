"""Read-only authentication for future hosted KLE host-effect artifacts."""

import hashlib
import json
import os
import subprocess
from pathlib import Path

from d2_native.artifacts import archive_files
from d2_native.contract import REPO, decimal, positive, require
from d2_native.github_io import API, api, logs, page_items
from d2_native.shapes import sha
import host_effect_github_support as support


WORKFLOW = support.WORKFLOW
JOB_NAME = support.JOB_NAME
LEGACY_FORMAT = support.LEGACY_FORMAT
DOCUMENT_FORMAT = support.DOCUMENT_FORMAT
UNGROUP_FORMAT = support.UNGROUP_FORMAT
TRANSFER_FORMAT = support.TRANSFER_FORMAT
POSITION_FORMAT = support.POSITION_FORMAT
DOCUMENT_MEMBER = support.DOCUMENT_MEMBER
FORMAT_STEPS = support.FORMAT_STEPS
STEP_ORDER = support.STEP_ORDER
RUNNERS = support.RUNNERS
ARTIFACT_PREFIX = support.ARTIFACT_PREFIX
UPLOAD = support.UPLOAD
PROVENANCE_MARKER = support.PROVENANCE_MARKER

_artifact_name = support.artifact_name
_job = support.job
_uploaded_id = support.uploaded_id
_archive_format = support.archive_format


def producer_marker(git_cwd, artifact_path):
    """Build the log marker from the current checkout, GitHub environment and artifact file."""
    env = os.environ
    checkout = subprocess.run(
        ["git", "rev-parse", "HEAD"], cwd=git_cwd, check=True, capture_output=True, text=True,
    ).stdout.strip()
    sha(checkout)
    require(env.get("GITHUB_ACTIONS") == "true" and env.get("GITHUB_REPOSITORY") == REPO and
            env.get("GITHUB_SHA") == checkout, "host-effect provenance requires actual GitHub checkout")
    run_id, attempt = decimal(env.get("GITHUB_RUN_ID")), decimal(env.get("GITHUB_RUN_ATTEMPT"))
    profile = env.get("KLE_HOST_EFFECT_PROFILE")
    require(type(profile) is str and profile in RUNNERS, "invalid host-effect producer profile")
    artifact_bytes = Path(artifact_path).read_bytes()
    require(artifact_bytes, "host-effect provenance requires nonempty artifact bytes")
    value = dict(schema="kle.host-effect.provenance.v1", checkout_sha=checkout,
                 run_id=run_id, run_attempt=attempt, runner_profile=profile,
                 host_effect_sha256=hashlib.sha256(artifact_bytes).hexdigest())
    return PROVENANCE_MARKER + json.dumps(value, sort_keys=True, separators=(",", ":"))


def verify(run_id, attempt, candidate_sha, runner_profile):
    """Authenticate a successful hosted producer and return its verified ZIP members.

    Signature for a future join: verify(run_id, attempt, candidate_sha, runner_profile).
    No caller-provided repository, workflow, job, artifact, or step metadata is trusted.
    """
    positive(run_id)
    positive(attempt)
    sha(candidate_sha)
    require(type(runner_profile) is str and runner_profile in RUNNERS,
            "unapproved hosted runner profile")

    run = api(f"{API}/runs/{run_id}/attempts/{attempt}")
    require(type(run) is dict and type(run.get("id")) is int and run.get("id") == run_id and
            run.get("run_attempt") == attempt and
            type(run.get("run_attempt")) is int and
            run.get("repository", {}).get("full_name") == REPO and
            run.get("head_repository", {}).get("full_name") == REPO and
            run.get("event") == "workflow_dispatch" and
            run.get("path") == WORKFLOW and run.get("head_sha") == candidate_sha and
            run.get("status") == "completed" and run.get("conclusion") == "success",
            "unauthenticated or unsuccessful host-effect run")
    workflow_id = positive(run.get("workflow_id"))
    workflow = api(f"{API}/workflows/{workflow_id}")
    require(type(workflow) is dict and type(workflow.get("id")) is int and
            workflow.get("id") == workflow_id and
            workflow.get("path") == WORKFLOW, "host-effect workflow identity mismatch")

    jobs = page_items(f"{API}/runs/{run_id}/attempts/{attempt}/jobs", "jobs")
    job = support.job(jobs, run_id, attempt, candidate_sha, runner_profile)
    archive_format = support.archive_format(job["steps"])
    name = _artifact_name(run_id, attempt, runner_profile)
    raw_log, code = logs(run_id, job["id"], attempt)
    require(code == 0, "official host-effect job log fetch failed")
    # The downloaded ZIP must be digest-checked before its member hash can be compared.
    logged_id, logged_provenance = support.uploaded_id(raw_log, job["name"], name)

    artifacts = page_items(f"{API}/runs/{run_id}/artifacts", "artifacts")
    matches = [item for item in artifacts if item.get("name") == name]
    require(len(matches) == 1, "missing/duplicate exact host-effect artifact")
    artifact = matches[0]
    positive(artifact.get("id"))
    require(type(artifact.get("id")) is int and artifact["id"] == logged_id and
            artifact.get("expired") is False and
            type(artifact.get("size_in_bytes")) is int and
            0 < artifact["size_in_bytes"] <= 64 * 1024 * 1024,
            "artifact is not the artifact uploaded by this job")
    workflow_run = artifact.get("workflow_run")
    require(type(workflow_run) is dict and type(workflow_run.get("id")) is int and
            workflow_run.get("id") == run_id and
            workflow_run.get("head_sha") == candidate_sha,
            "artifact run/candidate mismatch")
    require(type(artifact.get("digest")) is str and artifact["digest"].startswith("sha256:"),
            "artifact lacks GitHub digest")
    sha(artifact["digest"][7:], 64)
    files = archive_files(api(f"{API}/artifacts/{artifact['id']}/zip", binary=True), artifact)
    require(files, "empty host-effect artifact")
    require((DOCUMENT_MEMBER in files) == (archive_format == DOCUMENT_FORMAT),
            "host-effect ZIP does not match the selected diagnostic format")
    host_effect = files.get("host-effect.json")
    require(type(host_effect) is bytes and host_effect, "missing host-effect.json in authenticated artifact")
    expected_provenance = dict(schema="kle.host-effect.provenance.v1", checkout_sha=candidate_sha,
                               run_id=run_id, run_attempt=attempt, runner_profile=runner_profile,
                               host_effect_sha256=hashlib.sha256(host_effect).hexdigest())
    expected_encoded = json.dumps(expected_provenance, sort_keys=True, separators=(",", ":"))
    require(logged_provenance == expected_encoded, "host-effect provenance mismatch")
    return dict(repository=REPO, workflow=WORKFLOW, workflow_id=workflow_id,
                run_id=run_id, run_attempt=attempt, candidate_sha=candidate_sha,
                runner_profile=runner_profile, runner=RUNNERS[runner_profile],
                job_id=job["id"], artifact_name=name, artifact_id=artifact["id"],
                artifact_digest=artifact["digest"], archive_format=archive_format, files=files)


def verify_all(run_id, attempt, candidate_sha):
    """Authenticate all fixed runner profiles as one all-or-nothing evidence set."""
    positive(run_id)
    positive(attempt)
    sha(candidate_sha)

    results = {}
    job_ids, artifact_ids = set(), set()
    for profile in RUNNERS:
        result = verify(run_id, attempt, candidate_sha, profile)
        require(type(result) is dict and
                type(result.get("run_id")) is int and result["run_id"] == run_id and
                type(result.get("run_attempt")) is int and result["run_attempt"] == attempt and
                result.get("candidate_sha") == candidate_sha and
                result.get("runner_profile") == profile,
                "host-effect aggregate identity mismatch")
        job_id, artifact_id = positive(result.get("job_id")), positive(result.get("artifact_id"))
        require(job_id not in job_ids and artifact_id not in artifact_ids,
                "duplicate host-effect job or artifact ID")
        job_ids.add(job_id)
        artifact_ids.add(artifact_id)
        results[profile] = result
    require(len(results) == len(RUNNERS), "incomplete host-effect aggregate")
    return results
