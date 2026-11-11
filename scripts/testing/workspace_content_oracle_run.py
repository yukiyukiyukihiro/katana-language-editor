"""Private real-binary differential loop; callers must supply guarded build evidence."""

import gzip
import hashlib
import json
import math
import time
from pathlib import Path

from workspace_content_oracle_cases import cases, expected_fixture, materialize
from workspace_content_oracle_comparison import compare_responses, verify_fixture
from workspace_content_oracle_fixture_lease import owned_workspace
from workspace_content_oracle_process import run_leaf
from workspace_content_oracle_receipts import digest, validate_pair
from workspace_content_oracle_wire import validate_response


def _identity(path):
    value = path.stat()
    return value.st_dev, value.st_ino, value.st_size, value.st_mtime_ns, value.st_ctime_ns


def _canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True,
                      separators=(",", ":")).encode("utf-8")


def run_comparison(root, frame, context, receipts, package_ids, compiler_outputs,
                   invocations, exit_codes, source_after_snapshots, run_deadline,
                   *, before_launch=None):
    """Not a build/resource guard, native UI test, or public release artifact producer."""
    if before_launch is not None and not callable(before_launch):
        raise TypeError("before_launch must be callable or None")
    if (type(run_deadline) not in (int, float)
            or type(run_deadline) is float and not math.isfinite(run_deadline)):
        raise ValueError("deadline must be a finite absolute monotonic time")
    now = time.monotonic()
    if run_deadline <= now:
        raise TimeoutError("comparison deadline expired")
    if run_deadline > now + 600:
        raise ValueError("comparison deadline exceeds the 600-second limit")
    paths = validate_pair(root, receipts, context, package_ids, compiler_outputs,
                          invocations, exit_codes, source_after_snapshots)
    identities = {role: _identity(path) for role, path in paths.items()}
    frame = Path(frame).resolve(strict=True)
    report = frame / "workspace-content-comparisons.jsonl.gz"
    with owned_workspace(frame) as workspace:
        candidate_files = materialize(workspace)
        expected = expected_fixture()
        verify_fixture(workspace, expected)
        with report.open("xb") as raw:
            with gzip.GzipFile(filename="", fileobj=raw, mode="wb", mtime=0) as output:
                checked = _write_cases(paths, identities, workspace, candidate_files,
                                       expected, context["run_nonce"], output, run_deadline,
                                       before_launch=before_launch)
        for role, path in paths.items():
            if (_identity(path) != identities[role]
                    or digest(path) != receipts[role]["artifact_sha256"]):
                raise ValueError("comparison executable changed during the run")
        if time.monotonic() >= run_deadline:
            raise TimeoutError("comparison postflight exceeded the run deadline")
    if checked != 1064:
        raise ValueError("comparison did not execute the full 1040+24 case corpus")
    report_sha256 = digest(report)
    if time.monotonic() >= run_deadline:
        raise TimeoutError("comparison cleanup exceeded the run deadline")
    return dict(schema="kle.private-workspace-content-comparison.v1", release_evidence=False,
                run_nonce=context["run_nonce"], cases_checked=checked,
                report_sha256=report_sha256, workspace_removed=not workspace.exists())


def _write_cases(paths, identities, workspace, candidates, expected, nonce, output, deadline,
                 *, before_launch=None):
    checked = 0
    for case in cases():
        if time.monotonic() >= deadline:
            raise TimeoutError("comparison run deadline exceeded")
        request = _canonical(case.request(workspace, tuple(candidates)))
        responses = _execute_case(paths, identities, request, case, candidates, deadline,
                                  before_launch=before_launch)
        compare_responses(case, responses["reference"], responses["consumer"])
        verify_fixture(workspace, expected)
        output.write(_canonical(dict(
            case=case.name, request_sha256=hashlib.sha256(request).hexdigest(),
            run_nonce=nonce, responses=responses)) + b"\n")
        checked += 1
    return checked


def _execute_case(paths, identities, request, case, candidates, run_deadline, *, before_launch=None):
    responses = {}
    for role, path in paths.items():
        if _identity(path) != identities[role]:
            raise ValueError("comparison executable identity changed")
        if before_launch is not None:
            before_launch()
        result = run_leaf([str(path)], request, min(time.monotonic() + 30, run_deadline))
        if result.returncode != 0:
            raise RuntimeError(f"{role} exited {result.returncode}: {result.stderr!r}")
        if result.stderr:
            raise ValueError(f"unexpected successful {role} stderr: {result.stderr!r}")
        responses[role] = validate_response(result.stdout, role, candidates, case.limit)
    return responses
