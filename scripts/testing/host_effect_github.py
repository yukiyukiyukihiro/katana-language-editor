"""Read-only authentication for future hosted KLE host-effect artifacts."""

import hashlib
import json
import os
import re
import subprocess
from pathlib import Path

from d2_native.artifacts import archive_files
from d2_native.contract import REPO, decimal, positive, require
from d2_native.github_io import API, api, logs, page_items
from kle_host_workflow_logs import records as log_records, proof_like
from d2_native.shapes import sha


WORKFLOW = ".github/workflows/kle-host-effect.yml"
JOB_NAME = "KLE Host Effect"
LEGACY_FORMAT = "legacy"
DOCUMENT_FORMAT = "collapse-document-v1"
UNGROUP_FORMAT = "tab-ungroup-v1"
TRANSFER_FORMAT = "tab-transfer-v1"
POSITION_FORMAT = "tab-position-reorder-v1"
DOCUMENT_MEMBER = DOCUMENT_FORMAT + ".json"
FORMAT_STEPS = {
    LEGACY_FORMAT: "Select legacy diagnostic archive",
    DOCUMENT_FORMAT: "Select collapse document diagnostic archive",
    UNGROUP_FORMAT: "Select tab ungroup diagnostic archive",
    TRANSFER_FORMAT: "Select tab transfer diagnostic archive",
    POSITION_FORMAT: "Select tab position reorder diagnostic archive",
}
STEP_ORDER = (
    "Checkout KLE",
    "Capture host effect",
    "Verify host effect",
    "Upload host effect artifact",
)
RUNNERS = {
    "linux": "ubuntu-latest",
    "macos": "macos-latest",
    "windows": "windows-latest",
}
ARTIFACT_PREFIX = "kle-host-effect"
UPLOAD = re.compile(
    r"Artifact (?P<name>kle-host-effect-[1-9][0-9]*-[1-9][0-9]*-(?:linux|macos|windows)) "
    r"has been successfully uploaded! Final size is [1-9][0-9]* bytes\. "
    r"Artifact ID is (?P<id>[1-9][0-9]*)\.?",
)
PROVENANCE_MARKER = "KLE_HOST_EFFECT_PROVENANCE_V1="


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


def _artifact_name(run_id, attempt, profile):
    return f"{ARTIFACT_PREFIX}-{run_id}-{attempt}-{profile}"


def _job(jobs, run_id, attempt, trigger_sha, profile):
    require(type(jobs) is list and all(type(job) is dict for job in jobs), "invalid host-effect jobs")
    matches = [job for job in jobs if job.get("name") == f"{JOB_NAME} ({profile})"]
    require(len(matches) == 1, "missing/duplicate host-effect job")
    job = matches[0]
    positive(job.get("id"))
    require(type(job.get("run_id")) is int and job["run_id"] == run_id and
            type(job.get("run_attempt")) is int and job["run_attempt"] == attempt and
            job.get("head_sha") == trigger_sha and job.get("status") == "completed" and
            job.get("conclusion") == "success", "host-effect job run mismatch or failure")
    labels = job.get("labels")
    require(labels == [RUNNERS[profile]] and job.get("runner_group_name") == "GitHub Actions",
            "host-effect runner profile mismatch")
    steps, positions, numbers = job.get("steps"), [], []
    require(type(steps) is list, "missing host-effect steps")
    for name in STEP_ORDER:
        found = [(index, step) for index, step in enumerate(steps)
                 if type(step) is dict and step.get("name") == name]
        require(len(found) == 1 and found[0][1].get("status") == "completed" and
                found[0][1].get("conclusion") == "success", "host-effect step missing/failed/duplicate")
        numbers.append(positive(found[0][1].get("number")))
        positions.append(found[0][0])
    require(positions == sorted(set(positions)) and numbers == sorted(set(numbers)),
            "host-effect steps out of order")
    return job


def _uploaded_id(raw_log, expected_job, expected_name):
    records, markers, upload_positions = [], [], []
    for index, step, body in log_records(raw_log, expected_job):
        match = UPLOAD.fullmatch(body)
        if proof_like(body) and match is None and PROVENANCE_MARKER not in body:
            raise ValueError("malformed host upload proof")
        if PROVENANCE_MARKER in body:
            require(body.startswith(PROVENANCE_MARKER) and
                    step == STEP_ORDER[2], "host-effect provenance outside verification step")
            markers.append((index, _logged_marker(body)))
        if match:
            require(step == STEP_ORDER[-1], "artifact upload outside upload step")
            records.append((match.group("name"), int(match.group("id"))))
            upload_positions.append(index)
    matches = [artifact_id for name, artifact_id in records if name == expected_name]
    require(len(matches) == 1 and len(records) == 1,
            "job log does not prove one exact artifact upload")
    require(len(markers) == 1 and len(upload_positions) == 1 and markers[0][0] < upload_positions[0],
            "missing, misplaced, duplicate or mismatched host-effect provenance")
    return matches[0], markers[0][1]


def _archive_format(steps):
    matches = [(index, step) for index, step in enumerate(steps)
               if type(step) is dict and step.get("name") in FORMAT_STEPS.values()]
    if not matches:
        return LEGACY_FORMAT
    names = {step["name"] for _, step in matches}
    historic = {FORMAT_STEPS[key] for key in (LEGACY_FORMAT, DOCUMENT_FORMAT)}
    require(len(matches) == len(names) and names in (
        historic, {FORMAT_STEPS[key] for key in (LEGACY_FORMAT, DOCUMENT_FORMAT,
                                                 UNGROUP_FORMAT, TRANSFER_FORMAT)},
        set(FORMAT_STEPS.values())),
            "missing or duplicate host-effect format step")
    capture = next((index, positive(step.get("number"))) for index, step in enumerate(steps)
                   if type(step) is dict and step.get("name") == STEP_ORDER[1])
    by_name = {name: key for key, name in FORMAT_STEPS.items()}
    selected, numbers = [], set()
    for index, step in matches:
        number = positive(step.get("number"))
        require(index < capture[0] and number < capture[1] and
                step.get("status") == "completed" and
                step.get("conclusion") in ("success", "skipped"), "invalid host-effect format step")
        numbers.add(number)
        if step["conclusion"] == "success":
            selected.append(by_name[step["name"]])
    if len(names) in (len(FORMAT_STEPS) - 1, len(FORMAT_STEPS)):
        require(len(numbers) == len(matches), "duplicate host-effect format step number")
    require(len(selected) == 1, "expected exactly one selected host-effect format")
    return selected[0]


def _logged_marker(body):
    encoded = body[len(PROVENANCE_MARKER):]
    try:
        value = json.loads(encoded, object_pairs_hook=_unique_json_pairs)
    except (json.JSONDecodeError, ValueError) as error:
        raise ValueError("invalid host-effect provenance JSON") from error
    require(type(value) is dict and json.dumps(value, sort_keys=True, separators=(",", ":")) == encoded,
            "noncanonical host-effect provenance JSON")
    return encoded


def _unique_json_pairs(pairs):
    value = {}
    for key, item in pairs:
        require(key not in value, "duplicate host-effect provenance field")
        value[key] = item
    return value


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
    job = _job(jobs, run_id, attempt, candidate_sha, runner_profile)
    archive_format = _archive_format(job["steps"])
    name = _artifact_name(run_id, attempt, runner_profile)
    raw_log, code = logs(run_id, job["id"], attempt)
    require(code == 0, "official host-effect job log fetch failed")
    # The downloaded ZIP must be digest-checked before its member hash can be compared.
    logged_id, logged_provenance = _uploaded_id(raw_log, job["name"], name)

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
