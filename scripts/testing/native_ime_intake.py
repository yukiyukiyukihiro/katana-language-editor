"""Verify three-OS native IME evidence from the current GitHub release run."""

import argparse
from pathlib import Path
import subprocess
import sys
import tempfile
import zipfile

from d2_native.contract import decimal, positive, require
from d2_native.github_io import API, api, logs
from d2_native.github_metadata import (
    caller_identity, validate_reference_ref, validate_workflow_identity, workflow_identity_path,
)
from d2_native.shapes import sha
from d2_native.source import digest, head, packed
from native_ime_artifact_proof import ARCHIVE_LIMIT, artifact_for, artifact_name, platform_record
from native_ime_job_admission import MAX_API_BYTES, authenticated_run, job_name
from native_ime_runner_admission import PLATFORMS
from native_ime_log_proof import log_proof

WORKFLOW = ".github/workflows/native-ime-acceptance.yml"
ROOT = Path(__file__).resolve().parents[2]


def _producer_ref(run, checkout_sha):
    references = run.get("referenced_workflows")
    require(type(references) is list and references, "native IME reusable workflow is missing")
    matches = []
    for item in references:
        require(type(item) is dict, "malformed reusable workflow reference")
        path, ref = workflow_identity_path(item.get("path"), qualified=True, ref_required=True)
        if path == WORKFLOW:
            matches.append((ref, sha(item.get("sha")), item.get("ref")))
    require(len(matches) == 1, "missing or duplicate native IME reusable workflow")
    validate_reference_ref(*matches[0], candidate_sha=checkout_sha)


def _artifacts(pages):
    require(type(pages) is list and pages, "native IME artifact pages missing")
    total, items, ids = None, [], set()
    for page in pages:
        require(type(page) is dict and type(page.get("total_count")) is int
                and page["total_count"] >= 0 and type(page.get("artifacts")) is list,
                "malformed native IME artifact page")
        total = page["total_count"] if total is None else total
        require(page["total_count"] == total, "native IME artifact totals changed")
        require(len(pages) == 1 or page["artifacts"], "unexpected empty artifact page")
        for item in page["artifacts"]:
            require(type(item) is dict, "malformed native IME artifact entry")
            artifact_id = positive(item.get("id"))
            require(artifact_id not in ids, "duplicate native IME artifact ID")
            ids.add(artifact_id)
            items.append(item)
    require(len(items) == total, "incomplete native IME artifact pages")
    return items


def authenticate(checkout_sha, trigger_sha, run_id, attempt):
    sha(checkout_sha)
    run, jobs = authenticated_run(trigger_sha, run_id, attempt)
    caller = caller_identity(run, None)
    validate_workflow_identity(api(f"{API}/workflows/{caller['workflow_id']}",
                                   max_bytes=MAX_API_BYTES), caller)
    _producer_ref(run, checkout_sha)
    artifacts = _artifacts(api(f"{API}/runs/{run_id}/artifacts?per_page=100", pages=True,
                               max_bytes=MAX_API_BYTES))
    index = dict(schema="kle-native-ime-trusted-index-v1", checkout_sha=checkout_sha,
                 run_id=str(run_id), attempt=str(attempt), platforms={})
    bundles = {}
    for platform in PLATFORMS:
        name = artifact_name(run_id, attempt, platform)
        raw_log, code = logs(run_id, jobs[platform]["job_id"], attempt)
        require(code == 0, "official native IME log fetch failed")
        artifact_id, marker = log_proof(raw_log, job_name(platform), name)
        artifact = artifact_for(artifacts, name, artifact_id, run_id, trigger_sha)
        raw_zip = api(f"{API}/artifacts/{artifact_id}/zip", binary=True, max_bytes=ARCHIVE_LIMIT)
        files, hashes = platform_record(raw_zip, artifact, marker, platform=platform,
                                        checkout_sha=checkout_sha, run_id=run_id, attempt=attempt,
                                        runner_name=jobs[platform]["runner_name"])
        bundles[platform] = files
        index["platforms"][platform] = hashes
    return index, bundles


def verify_native_ime(checkout_sha, trigger_sha, run_id, attempt):
    require(head(ROOT) == sha(checkout_sha), "not the expected native IME verifier checkout")
    index, bundles = authenticate(checkout_sha, trigger_sha, run_id, attempt)
    encoded = packed(index)
    with tempfile.TemporaryDirectory(prefix="kle-native-ime-intake-") as work:
        candidate = Path(work) / "candidate"
        for platform, files in bundles.items():
            directory = candidate / platform
            directory.mkdir(parents=True)
            for name, content in files.items():
                (directory / name).write_bytes(content)
        external_index = Path(work) / "trusted-index.json"
        external_index.write_bytes(encoded)
        subprocess.run(["cargo", "run", "--locked", "-p", "kle-storybook", "--features",
                        "native-acceptance", "--", "--verify-native-ime", str(candidate),
                        str(external_index), digest(encoded), checkout_sha, str(run_id), str(attempt)],
                       cwd=ROOT, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout_sha", help="independently selected candidate checkout SHA")
    parser.add_argument("trigger_sha", help="GitHub run head SHA, which can differ from checkout")
    parser.add_argument("run_id")
    parser.add_argument("attempt")
    args = parser.parse_args()
    try:
        verify_native_ime(args.checkout_sha, args.trigger_sha, decimal(args.run_id), decimal(args.attempt))
    except (OSError, subprocess.SubprocessError, ValueError, zipfile.BadZipFile) as error:
        print(f"native IME intake failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
