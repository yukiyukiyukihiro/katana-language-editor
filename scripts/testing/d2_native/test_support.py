"""Synthetic data only: never mutate process environment or access clipboard."""

from pathlib import Path

from .contract import HOST_TARGET, JOB, NATIVE, REPO, ROOT_TARGET, base_ids, strict_json

SHA = "a" * 40


def frame_fixture():
    return {"schema": "kle.d2.native-copy.frames.v1", "frames": [
        dict(frame_index=index, sentinel_verified=True, selection_anchor=3, selection_focus=2,
             selected_text="c", copy_verified=True, effects=1, applied=1,
             state_unchanged=True, filesystem_unchanged=True) for index in (0, 1)]}


def result_fixture(name=NATIVE, status="ok", count=1, failed=0, ignored=0):
    return (f"    Running tests/workspace_projection_candidate.rs "
            f"(target/debug/deps/{ROOT_TARGET}-0123456789abcdef)\n\n"
            f"running {count} test\ntest {name} ... {status}\n\n"
            f"test result: ok. {count} passed; {failed} failed; {ignored} ignored; "
            "0 measured; 24 filtered out; finished in 0.01s\n").encode()


def environment_fixture():
    return dict(GITHUB_ACTIONS="true", GITHUB_REPOSITORY=REPO, GITHUB_SHA=SHA,
                RUNNER_OS="macOS", RUNNER_ENVIRONMENT="github-hosted",
                KLE_D2_NATIVE_ISOLATED="1", KLE_D2_NATIVE_RUNNER_OS="macOS",
                KLE_D2_NATIVE_RUNNER_ENVIRONMENT="github-hosted", KLE_D2_NATIVE_STEP="native-copy",
                KLE_D2_NATIVE_EXPECTED_SHA=SHA, GITHUB_RUN_ID="123", GITHUB_RUN_ATTEMPT="2")


def job_fixture():
    return dict(id=7, run_id=123, run_attempt=2, head_sha=SHA, name=JOB,
                status="completed", conclusion="success", labels=["macOS", "macos-latest", "ARM64"],
                runner_group_name="GitHub Actions", runner_name="GitHub Actions 1",
                steps=[dict(name=name, number=index, status="completed", conclusion="success")
                       for index, name in enumerate(("Checkout KLE", "checkout-provenance", "native-execution", "native-verification"), 1)])


def run_fixture():
    return dict(id=123, run_attempt=2, head_sha="b" * 40, repository=dict(full_name=REPO),
                path=".github/workflows/test-and-build.yml", workflow_id=273414329,
                event="pull_request",
                referenced_workflows=[dict(path=REPO + "/.github/workflows/d2-native-acceptance.yml@main",
                                           ref="refs/heads/main", sha="d" * 40)],
                status="in_progress", conclusion=None)


def artifact_fixture():
    return dict(id=9, name="kle-d2-native-123-2", expired=False, size_in_bytes=1024,
                workflow_run=dict(id=123, head_sha=SHA), digest="sha256:" + "b" * 64)


def original_ids():
    path = Path(__file__).with_name("base25.json")
    return base_ids(strict_json(path.read_bytes()))
