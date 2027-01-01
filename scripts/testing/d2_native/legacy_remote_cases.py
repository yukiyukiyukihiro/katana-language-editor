"""Original CI admission and remote metadata assertions; no remote IO."""

from .contract import REPO, qualify, qualify_verification
from .github_metadata import current_artifact, native_job, validate_run
from .test_support import SHA, artifact_fixture, environment_fixture, job_fixture, run_fixture


def qualification(case):
    case.assertEqual(qualify(environment_fixture(), "Darwin", SHA), (123, 2))


def qualification_rejections(case):
    env = environment_fixture()
    for key in env:
        changed = dict(env)
        changed.pop(key)
        with case.assertRaises(ValueError):
            qualify(changed, "Darwin", SHA)
    for system in ("Linux", "Windows"):
        with case.assertRaises(ValueError):
            qualify(env, system, SHA)
    for value in ("0", "01", "-1", "true"):
        with case.assertRaises(ValueError):
            qualify(dict(env, GITHUB_RUN_ID=value), "Darwin", SHA)


def run_identity(case):
    run = run_fixture()
    identity = validate_run(run, 123, 2, SHA, "pull_request", "refs/pull/16/merge")
    case.assertEqual(identity["trigger_head_sha"], "b" * 40)
    case.assertEqual(identity["checkout_sha"], SHA)
    for field, value in (("id", 122), ("run_attempt", 1), ("head_sha", "not-sha"),
                         ("repository", {"full_name": "unknown/repo"})):
        changed = dict(run)
        changed[field] = value
        with case.assertRaises(ValueError):
            validate_run(changed, 123, 2, SHA, "pull_request", "refs/pull/16/merge")


def run_profile_rejections(case):
    import copy
    original = run_fixture()
    mutations = (
        lambda value: value.update(path=".github/workflows/unrelated.yml"),
        lambda value: value.update(referenced_workflows=[]),
        lambda value: value["referenced_workflows"][0].update(path=REPO + "/.github/workflows/unrelated.yml@main"),
        lambda value: value["referenced_workflows"][0].update(ref="refs/heads/other"),
        lambda value: value["referenced_workflows"][0].update(sha="not-a-sha"),
        lambda value: value.update(event="workflow_run"),
    )
    for mutate in mutations:
        changed = copy.deepcopy(original)
        mutate(changed)
        with case.assertRaises(ValueError):
            validate_run(changed, 123, 2, SHA, "pull_request", "refs/pull/16/merge")


def workflow_id_path_binding(case):
    from .github_metadata import validate_workflow_identity
    identity = validate_run(run_fixture(), 123, 2, SHA, "pull_request", "refs/pull/16/merge")
    validate_workflow_identity(dict(id=identity["workflow_id"], path=identity["caller_path"]), identity)
    for changed in (dict(id=1, path=identity["caller_path"]),
                    dict(id=identity["workflow_id"], path=".github/workflows/unrelated.yml")):
        with case.assertRaises(ValueError):
            validate_workflow_identity(changed, identity)


def job_steps(case):
    job = job_fixture()
    case.assertEqual(native_job([job], 123, 2, SHA), job)
    with case.assertRaises(ValueError):
        native_job([job, job], 123, 2, SHA)


def job_skipped_missing(case):
    for index in (0, 1):
        for conclusion in ("skipped", "cancelled", "failure", None):
            job = job_fixture()
            job["steps"][index]["conclusion"] = conclusion
            with case.assertRaises(ValueError):
                native_job([job], 123, 2, SHA)
        job = job_fixture()
        del job["steps"][index]
        with case.assertRaises(ValueError):
            native_job([job], 123, 2, SHA)


def job_hosted(case):
    for labels in (["self-hosted", "macOS", "macos-latest"], ["macOS"], ["ubuntu-latest"]):
        job = job_fixture()
        job["labels"] = labels
        with case.assertRaises(ValueError):
            native_job([job], 123, 2, SHA)
    job = job_fixture()
    job["runner_group_name"] = "personal"
    with case.assertRaises(ValueError):
        native_job([job], 123, 2, SHA)


def job_run_source(case):
    for field, value in (("run_id", 122), ("run_attempt", 1), ("head_sha", "f" * 40),
                         ("conclusion", "failure"), ("status", "in_progress")):
        job = job_fixture()
        job[field] = value
        with case.assertRaises(ValueError):
            native_job([job], 123, 2, SHA)


def artifact_identity(case):
    value = artifact_fixture()
    case.assertEqual(current_artifact([value], 123, 2, SHA), value)


def artifact_forgery(case):
    for field, value in (("name", "kle-d2-native-123-1"), ("expired", True),
                         ("digest", "https://unknown.invalid/fake"),
                         ("workflow_run", {"id": 123, "head_sha": "f" * 40})):
        changed = artifact_fixture()
        changed[field] = value
        with case.assertRaises(ValueError):
            current_artifact([changed], 123, 2, SHA)
    with case.assertRaises(ValueError):
        current_artifact([artifact_fixture(), artifact_fixture()], 123, 2, SHA)


def verification_without_native_markers(case):
    env = {key: value for key, value in environment_fixture().items()
           if not key.startswith("KLE_D2_NATIVE_")}
    case.assertIsNone(qualify_verification(env, "Darwin", SHA, 123, 2))
    with case.assertRaises(ValueError):
        qualify(env, "Darwin", SHA)


def verification_rejects_wrong_context(case):
    env = {key: value for key, value in environment_fixture().items()
           if not key.startswith("KLE_D2_NATIVE_")}
    for key in env:
        changed = dict(env)
        changed.pop(key)
        with case.assertRaises(ValueError):
            qualify_verification(changed, "Darwin", SHA, 123, 2)
    for run_id, attempt in ((124, 2), (123, 1), (True, 2)):
        with case.assertRaises(ValueError):
            qualify_verification(env, "Darwin", SHA, run_id, attempt)
    with case.assertRaises(ValueError):
        qualify_verification(env, "Linux", SHA, 123, 2)
