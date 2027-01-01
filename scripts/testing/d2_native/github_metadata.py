"""Authenticated trigger identity is distinct from tested checkout identity."""

from .contract import JOB, REPO, positive, require
from .shapes import sha

STEP_ORDER = ("Checkout KLE", "checkout-provenance", "native-execution", "native-verification")
CALLER_PROFILES = {
    ".github/workflows/test-and-build.yml": frozenset(("push", "pull_request")),
    ".github/workflows/release-preflight.yml": frozenset(("pull_request", "workflow_dispatch")),
    ".github/workflows/release.yml": frozenset(("pull_request", "workflow_dispatch")),
}
REUSABLE_PATH = ".github/workflows/d2-native-acceptance.yml"
RELEASE_AUXILIARY_PATHS = frozenset((".github/workflows/source-closure.yml",))
RELEASE_GENERATION_PATH = ".github/workflows/source-closure-generation.yml"
RELEASE_IME_PATH = ".github/workflows/native-ime-acceptance.yml"


def workflow_identity_path(value, qualified=False, ref_required=False):
    require(type(value) is str and value.count("@") <= 1, "invalid workflow path/ref")
    if "@" in value:
        path, ref = value.rsplit("@", 1)
        require(ref and not ref.startswith("/") and ".." not in ref.split("/"), "invalid workflow ref")
    else:
        path, ref = value, None
        require(not ref_required, "workflow ref missing")
    prefix = REPO + "/"
    if path.startswith(prefix):
        path = path[len(prefix):]
    elif qualified:
        require(False, "reusable workflow path must identify this repository")
    require(path.startswith(".github/workflows/") and ".." not in path.split("/"),
            "invalid workflow file path")
    return path, ref


def caller_identity(run, event_name):
    caller_path, caller_ref = workflow_identity_path(run.get("path"))
    workflow_id = positive(run.get("workflow_id"))
    require(caller_path in CALLER_PROFILES and run.get("event") in CALLER_PROFILES[caller_path],
            "unapproved native caller workflow profile")
    if event_name is not None:
        require(run.get("event") == event_name, "run event mismatch")
    require(run.get("status") in ("in_progress", "completed"), "run not active/completed")
    if run["status"] == "completed":
        require(run.get("conclusion") == "success", "run did not succeed")
    return dict(trigger_head_sha=sha(run.get("head_sha")), caller_path=caller_path,
                caller_ref=caller_ref, workflow_id=workflow_id)


def validate_reference_ref(path_ref, reusable_sha, optional_ref, candidate_sha=None):
    if candidate_sha is not None:
        require(reusable_sha == candidate_sha, "reusable workflow is not pinned to candidate SHA")
    if optional_ref is None:
        require(path_ref == reusable_sha, "SHA-pinned reusable path/ref mismatch")
    else:
        require(type(optional_ref) is str and optional_ref and
                (path_ref == optional_ref or optional_ref == "refs/heads/" + path_ref or
                 optional_ref == "refs/tags/" + path_ref), "reusable workflow ref/path mismatch")


def _allowed_reference_shapes(caller_path):
    allowed_shapes = (frozenset((REUSABLE_PATH,)),)
    if caller_path == ".github/workflows/release.yml":
        allowed_shapes = (
            frozenset((REUSABLE_PATH,)),
            frozenset((REUSABLE_PATH, *RELEASE_AUXILIARY_PATHS)),
            frozenset((REUSABLE_PATH, *RELEASE_AUXILIARY_PATHS, RELEASE_GENERATION_PATH)),
            frozenset((REUSABLE_PATH, *RELEASE_AUXILIARY_PATHS, RELEASE_GENERATION_PATH, RELEASE_IME_PATH)),
        )
    return allowed_shapes


def _parse_references(references):
    parsed = []
    for reference in references:
        require(type(reference) is dict, "invalid reusable workflow identity")
        path, path_ref = workflow_identity_path(reference.get("path"), qualified=True, ref_required=True)
        reference_sha = sha(reference.get("sha"))
        optional_ref = reference.get("ref")
        parsed.append((path, path_ref, reference_sha, optional_ref))
    return parsed


def reusable_identity(run, caller_path, event_ref, candidate_sha):
    references = run.get("referenced_workflows")
    require(type(references) is list and references,
            "unapproved reusable workflow references")
    parsed = _parse_references(references)
    paths = [item[0] for item in parsed]
    shape = frozenset(paths)
    require(len(paths) == len(shape) and shape in _allowed_reference_shapes(caller_path),
            "unapproved reusable workflow reference shape")
    strict_candidate_pin = caller_path == ".github/workflows/release.yml" and RELEASE_GENERATION_PATH in shape
    for path, path_ref, reference_sha, optional_ref in parsed:
        validate_reference_ref(path_ref, reference_sha, optional_ref,
                               candidate_sha if strict_candidate_pin else None)
    native_path = REUSABLE_PATH
    native = next(reference for reference in references
                  if workflow_identity_path(reference["path"], qualified=True, ref_required=True)[0] == native_path)
    reusable_path, _ = workflow_identity_path(native["path"], qualified=True, ref_required=True)
    reusable_sha = sha(native["sha"])
    optional_ref = native.get("ref")
    if event_ref is not None:
        require(type(event_ref) is str and event_ref, "invalid provenance event ref")
    return dict(reusable_path=reusable_path, reusable_ref=optional_ref, reusable_sha=reusable_sha)


def validate_run(run, run_id, attempt, checkout, event_name=None, event_ref=None):
    sha(checkout)
    require(type(run) is dict and type(run.get("id")) is int and run["id"] == run_id,
            "forged GitHub run")
    require(type(run.get("run_attempt")) is int and run["run_attempt"] == attempt and
            run.get("repository", {}).get("full_name") == REPO, "run/repository mismatch")
    caller = caller_identity(run, event_name)
    reusable = reusable_identity(run, caller["caller_path"], event_ref, checkout)
    return dict(**caller, **reusable, checkout_sha=checkout)


def validate_workflow_identity(value, identity):
    actual_path = value.get("path") if type(value) is dict else None
    if type(actual_path) is str:
        actual_path = workflow_identity_path(actual_path)[0]
    require(type(value) is dict and type(value.get("id")) is int and
            value["id"] == identity["workflow_id"] and actual_path == identity["caller_path"],
            "workflow ID/path mismatch")
    return value


def native_job(jobs, run_id, attempt, trigger):
    matches = [job for job in jobs if job.get("name") == JOB or
               str(job.get("name", "")).endswith(" / " + JOB)]
    require(len(matches) == 1, "missing/ambiguous native job")
    job = matches[0]
    positive(job.get("id"))
    require(type(job.get("run_id")) is int and job["run_id"] == run_id and
            type(job.get("run_attempt")) is int and job["run_attempt"] == attempt and
            job.get("head_sha") == trigger and job.get("status") == "completed" and
            job.get("conclusion") == "success", "native job not successful in current trigger/attempt")
    labels = job.get("labels", [])
    require(type(labels) is list and all(type(label) is str for label in labels), "invalid labels")
    labels = {label.lower() for label in labels}
    require("self-hosted" not in labels and "macos-latest" in labels and
            job.get("runner_group_name") == "GitHub Actions" and
            type(job.get("runner_name")) is str and job["runner_name"].startswith("GitHub Actions "),
            "native job is not fixed hosted Mac")
    validate_steps(job)
    return job


def validate_steps(job):
    steps, numbers = job.get("steps", []), []
    for name in STEP_ORDER:
        matches = [step for step in steps if step.get("name") == name]
        require(len(matches) == 1 and matches[0].get("status") == "completed" and
                matches[0].get("conclusion") == "success", "required step missing/skipped/failed")
        numbers.append(positive(matches[0].get("number")))
    require(numbers == sorted(set(numbers)), "checkout/provenance/native step order changed")


def current_artifact(artifacts, run_id, attempt, trigger):
    matches = [item for item in artifacts if item.get("name") == f"kle-d2-native-{run_id}-{attempt}"]
    require(len(matches) == 1, "missing/ambiguous current artifact")
    artifact = matches[0]
    positive(artifact.get("id"))
    require(artifact.get("expired") is False and type(artifact.get("size_in_bytes")) is int and
            0 < artifact["size_in_bytes"] <= 64 * 1024 * 1024, "invalid/expired artifact")
    workflow = artifact.get("workflow_run", {})
    require(type(workflow.get("id")) is int and workflow["id"] == run_id and
            workflow.get("head_sha") == trigger, "artifact trigger/run mismatch")
    require(type(artifact.get("digest")) is str and artifact["digest"].startswith("sha256:"),
            "artifact lacks digest")
    sha(artifact["digest"][7:], 64)
    return artifact
