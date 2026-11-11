"""Actual run/attempt/job/log/source/artifact proof, not local JSON assertions."""

from .artifacts import archive_files
from .contract import positive, require
from .github_io import API, REPO_API, api, logs, page_items
from .github_metadata import current_artifact, native_job, validate_run, validate_workflow_identity
from .job_logs import extract
from .process import raw_for
from .provenance import validate as validate_provenance
from .workflow_proof import PROOF_FILES, WORKFLOW, contents
from . import case_proof
from .case_receipts import child_bytes
from .native_cases import CASES
from .case_artifacts import validate as validate_artifact_bytes
from .source import digest


def validate_reusable_source(identity, sources, raw):
    require(identity["reusable_path"] == WORKFLOW and WORKFLOW in sources and
            digest(raw) == sources[WORKFLOW],
            "executed reusable workflow bytes differ from checkout source manifest")
    case_proof.validate_workflow(raw)


def source_proof(receipt, identity):
    sha, sources = receipt["checkout_sha"], receipt["source_manifest"]
    for path in dict.fromkeys(PROOF_FILES + case_proof.PROOF_FILES):
        require(path in sources, "proof source missing from closure")
        response = api(f"{REPO_API}/contents/{path}?ref={sha}")
        raw = contents(response, path, sources[path])
        if path == PROOF_FILES[0]:
            case_proof.validate_workflow(raw)
    reusable = api(f"{REPO_API}/contents/{identity['reusable_path']}?ref={identity['reusable_sha']}")
    raw = contents(reusable, identity["reusable_path"], sources[WORKFLOW])
    validate_reusable_source(identity, sources, raw)


def caller_workflow_proof(identity):
    workflow = api(f"{API}/workflows/{identity['workflow_id']}")
    validate_workflow_identity(workflow, identity)


def artifact_proof(directory, receipt_bytes, receipt, artifact, job):
    step = next(step for step in job["steps"] if step.get("name") == "native-verification")
    require(type(artifact.get("created_at")) is str and type(step.get("completed_at")) is str
            and artifact["created_at"] >= step["completed_at"], "artifact predates verification step")
    files = archive_files(api(f"{API}/artifacts/{artifact['id']}/zip", binary=True), artifact)
    expected = {"receipt.json": receipt_bytes}
    expected.update((record["raw_path"], raw_for(directory, record)) for record in receipt["records"])
    expected.update((case["child_path"], child_bytes(directory, case)) for case in CASES)
    validate_artifact_bytes(files, expected)


def verify(directory, receipt_bytes, receipt, run_id, attempt, sha):
    positive(run_id)
    positive(attempt)
    require(receipt["mode"] == "native" and receipt["run_id"] == run_id and
            receipt["run_attempt"] == attempt and receipt["checkout_sha"] == sha, "wrong native receipt run")
    provenance = validate_provenance(receipt["checkout_provenance"])
    run = api(f"{API}/runs/{run_id}/attempts/{attempt}")
    identity = validate_run(run, run_id, attempt, sha, provenance["event_name"], provenance["event_ref"])
    caller_workflow_proof(identity)
    trigger = identity["trigger_head_sha"]
    job = native_job(page_items(f"{API}/runs/{run_id}/attempts/{attempt}/jobs", "jobs"), run_id, attempt, trigger)
    source_proof(receipt, identity)
    raw_log, code = logs(run_id, job["id"], attempt)
    extract(raw_log, code, job["name"], provenance)
    case_proof.extract(raw_log, code, job["name"], receipt)
    artifact = current_artifact(page_items(f"{API}/runs/{run_id}/artifacts", "artifacts"), run_id, attempt, trigger)
    artifact_proof(directory, receipt_bytes, receipt, artifact, job)
    return dict(run_id=run_id, run_attempt=attempt, **identity,
                job_id=job["id"], artifact_id=artifact["id"], artifact_digest=artifact["digest"])
