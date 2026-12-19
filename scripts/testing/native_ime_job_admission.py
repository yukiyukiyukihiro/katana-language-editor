"""Authenticate the candidate's dedicated native IME jobs, not their artifacts."""

import argparse
import json
import subprocess
import sys

from d2_native.contract import REPO, decimal, positive, require
from d2_native.github_io import API, api
from d2_native.github_metadata import caller_identity
from d2_native.shapes import sha
from native_ime_runner_admission import KLE_LABEL, PLATFORMS

WORKFLOWS = {".github/workflows/release.yml", ".github/workflows/release-preflight.yml"}
MAX_API_BYTES = 4 * 1024 * 1024
STEPS = (
    "Checkout KLE",
    "Require provisioned IME driver",
    "Build KLE Storybook",
    "Capture native IME",
    "Verify native IME evidence",
    "Upload native IME evidence",
)


def _same_id(value, expected):
    return type(value) is int and value == expected


def job_name(platform):
    return f"native-ime / Capture native IME ({platform})"


def _run(record, trigger_sha, run_id, attempt):
    require(type(record) is dict, "invalid native IME workflow run")
    require(_same_id(record.get("id"), run_id) and _same_id(record.get("run_attempt"), attempt)
            and record.get("head_sha") == trigger_sha, "native IME workflow identity mismatch")
    require(caller_identity(record, None)["caller_path"] in WORKFLOWS,
            "not a native IME release workflow")
    for key in ("repository", "head_repository"):
        repo = record.get(key)
        require(type(repo) is dict and repo.get("full_name") == REPO,
                "native IME workflow repository mismatch")


def _jobs(pages):
    require(type(pages) is list and pages, "missing native IME job pages")
    total = None
    jobs, seen = [], set()
    for page in pages:
        require(type(page) is dict and type(page.get("total_count")) is int
                and page["total_count"] >= 0 and type(page.get("jobs")) is list,
                "invalid native IME job page")
        total = page["total_count"] if total is None else total
        require(page["total_count"] == total, "native IME job totals disagree")
        require(len(pages) == 1 or page["jobs"], "unexpected empty native IME job page")
        for job in page["jobs"]:
            require(type(job) is dict and type(job.get("name")) is str, "invalid job entry")
            job_id = positive(job.get("id"))
            require(job_id not in seen, "duplicate native IME job ID")
            seen.add(job_id)
            jobs.append(job)
    require(total == len(jobs), "incomplete native IME job pages")
    return jobs


def _successful_steps(job):
    steps = job.get("steps")
    require(type(steps) is list and all(type(step) is dict for step in steps),
            "missing or malformed native IME steps")
    selected = [step for step in steps if step.get("name") in STEPS]
    require(tuple(step["name"] for step in selected) == STEPS,
            "missing, duplicate, or out-of-order native IME steps")
    numbers = [positive(step.get("number")) for step in selected]
    require(numbers == sorted(set(numbers)) and all(
        step.get("status") == "completed" and step.get("conclusion") == "success"
        for step in selected), "native IME step order or result mismatch")


def _job_record(job, platform, trigger_sha, run_id, attempt):
    require(_same_id(job.get("run_id"), run_id) and _same_id(job.get("run_attempt"), attempt)
            and job.get("head_sha") == trigger_sha and job.get("status") == "completed"
            and job.get("conclusion") == "success", "native IME job identity or result mismatch")
    labels = job.get("labels")
    group = job.get("runner_group_name")
    require(type(labels) is list and len(labels) == 3 and all(type(label) is str for label in labels)
            and {label.casefold() for label in labels} == {"self-hosted", platform, KLE_LABEL}
            and type(group) is str and group.strip() and group.strip().casefold() != "github actions",
            "native IME job did not use its dedicated platform runner")
    runner_name = job.get("runner_name")
    require(type(runner_name) is str and runner_name and runner_name == runner_name.strip()
            and runner_name.isprintable(), "invalid native IME runner name in official job")
    _successful_steps(job)
    return {"job_id": job["id"], "runner_id": positive(job.get("runner_id")),
            "runner_name": runner_name}


def admit_jobs(pages, *, trigger_sha, run_id, attempt):
    sha(trigger_sha)
    positive(run_id)
    positive(attempt)
    jobs = _jobs(pages)
    result = {}
    runners = set()
    for platform in PLATFORMS:
        name = job_name(platform)
        matches = [job for job in jobs if job["name"] == name]
        require(len(matches) == 1, f"expected one dedicated native IME job for {platform}")
        record = _job_record(matches[0], platform, trigger_sha, run_id, attempt)
        require(record["runner_id"] not in runners, "native IME runner reused across OSes")
        runners.add(record["runner_id"])
        result[platform] = record
    admitted_ids = {record["job_id"] for record in result.values()}
    require(not any(job["id"] not in admitted_ids and type(job.get("runner_id")) is int
                    and job["runner_id"] in runners for job in jobs),
            "native IME runner also executed an unrelated job")
    return result


def authenticated_run(trigger_sha, run_id, attempt):
    sha(trigger_sha)
    positive(run_id)
    positive(attempt)
    endpoint = f"{API}/runs/{run_id}/attempts/{attempt}"
    run = api(endpoint, max_bytes=MAX_API_BYTES)
    _run(run, trigger_sha, run_id, attempt)
    pages = api(f"{endpoint}/jobs?per_page=100", pages=True, max_bytes=MAX_API_BYTES)
    return run, admit_jobs(pages, trigger_sha=trigger_sha, run_id=run_id, attempt=attempt)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("trigger_sha", help="GitHub run head SHA, not the PR merge checkout SHA")
    parser.add_argument("run_id")
    parser.add_argument("attempt")
    args = parser.parse_args()
    try:
        _, report = authenticated_run(args.trigger_sha, decimal(args.run_id), decimal(args.attempt))
    except (OSError, subprocess.SubprocessError, ValueError) as error:
        print(f"native IME job admission failed: {error}", file=sys.stderr)
        return 1
    print(json.dumps(report, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
