"""Read-only authentication of the reviewed source ZIP from the reusable job."""

import re

import host_effect_github
from kle_host_workflow_source import MAX_TRANSFER_BYTES, source_zip
from d2_native.contract import REPO, positive, require
from d2_native.github_io import API, api, logs, page_items
from kle_host_workflow_logs import upload_id
from kle_host_workflow_inputs import checked_in_mapping
from d2_native.shapes import sha

SOURCE_JOB = "Generate reviewed source / Assemble and validate source closure input"
UPLOAD_STEP = "Upload reviewed source mapping"


def require_success(run_id, attempt, candidate):
    run = api(f"{API}/runs/{run_id}/attempts/{attempt}")
    require(type(run) is dict and type(run.get("id")) is int and run["id"] == run_id and
            type(run.get("run_attempt")) is int and run["run_attempt"] == attempt and
            run.get("head_sha") == candidate and run.get("event") == "workflow_dispatch" and
            run.get("path") == host_effect_github.WORKFLOW and
            run.get("repository", {}).get("full_name") == REPO and
            run.get("head_repository", {}).get("full_name") == REPO and
            run.get("status") == "completed" and run.get("conclusion") == "success",
            "reviewed source requires a completed, successful KLE host-effect attempt")


def source_job_id(run_id, attempt, candidate):
    jobs = page_items(f"{API}/runs/{run_id}/attempts/{attempt}/jobs", "jobs")
    matches = [job for job in jobs if job.get("name") == SOURCE_JOB]
    require(len(matches) == 1, "missing or duplicate reviewed source job")
    job = matches[0]
    require(positive(job.get("run_id")) == run_id and
            positive(job.get("run_attempt")) == attempt and job.get("head_sha") == candidate and
            job.get("status") == "completed" and job.get("conclusion") == "success" and
            job.get("labels") == ["ubuntu-latest"] and job.get("runner_group_name") == "GitHub Actions",
            "reviewed source job is not from the exact successful hosted attempt")
    verify_steps(job.get("steps"))
    return positive(job.get("id"))


def verify_steps(steps):
    require(type(steps) is list and all(type(step) is dict for step in steps),
            "missing or invalid reviewed source steps")
    positions, numbers = [], []
    for name in ("Checkout KLE", "Validate reviewed source mapping", UPLOAD_STEP):
        matches = [(index, step) for index, step in enumerate(steps) if step.get("name") == name]
        require(len(matches) == 1, f"missing or duplicate reviewed source step: {name}")
        index, step = matches[0]
        require(step.get("status") == "completed" and step.get("conclusion") == "success",
                f"reviewed source step failed: {name}")
        positions.append(index)
        numbers.append(positive(step.get("number")))
    require(positions == sorted(positions) and numbers == sorted(set(numbers)),
            "reviewed source steps are not in the required order")


def uploaded_source_id(raw, name):
    return upload_id(raw, SOURCE_JOB, UPLOAD_STEP, name,
                     predecessor="Validate reviewed source mapping")


def checked_artifact(artifacts, name, artifact_id, run_id, candidate):
    matches = [item for item in artifacts if item.get("name") == name]
    require(len(matches) == 1, "missing or duplicate exact reviewed source artifact")
    item = matches[0]
    require(positive(item.get("id")) == artifact_id and item.get("expired") is False and
            positive(item.get("size_in_bytes")) <= 64 * 1024 * 1024,
            "reviewed source artifact ID, expiry or size mismatch")
    run = item.get("workflow_run", {})
    require(positive(run.get("id")) == run_id and run.get("head_sha") == candidate,
            "reviewed source artifact run/candidate mismatch")
    digest = item.get("digest")
    require(type(digest) is str and digest.startswith("sha256:"), "missing reviewed source digest")
    sha(digest[7:], 64)
    return item


def download_reviewed(run_id, attempt, candidate):
    positive(run_id)
    positive(attempt)
    sha(candidate)
    require_success(run_id, attempt, candidate)
    name = f"source-closure-reviewed-mapping-{run_id}-{attempt}"
    job_id = source_job_id(run_id, attempt, candidate)
    raw, code = logs(run_id, job_id, attempt)
    require(code == 0, "official reviewed source job log fetch failed")
    artifact_id = uploaded_source_id(raw, name)
    artifacts = page_items(f"{API}/runs/{run_id}/artifacts", "artifacts")
    item = checked_artifact(artifacts, name, artifact_id, run_id, candidate)
    return source_zip(api(f"{API}/artifacts/{artifact_id}/zip", binary=True,
                          max_bytes=MAX_TRANSFER_BYTES),
                      item["digest"], checked_in_mapping())
