"""Capture and verify one hosted synthetic Storybook component diagnostic."""

import argparse
import os
import subprocess
from pathlib import Path

import kle_host_workflow_fs as safe
from kle_host_workflow_source import download_from_outputs

import host_effect_github
import host_effect_join
import kle_host_workflow_inputs as inputs
from d2_native.contract import decimal, require, strict_json
from prepare_tab_group_media_evidence import validate_output_path, verbatim_windows_path

COLLAPSE_TEST = ("functional_input::frame::two_stage_tests::tab_group_media::"
                 "collapse_click_media_and_settled_save_share_storybook_run")
TEST_CMD = ["cargo", "test", "--locked", "-p", "kle-storybook", "--bin", "kle-storybook",
            COLLAPSE_TEST, "--", "--exact"]


def require_one_test(listing):
    require([line for line in listing.splitlines() if line.strip()] ==
            [f"{COLLAPSE_TEST}: test", "1 test, 0 benchmarks"],
            "expected exactly one collapse test in the Storybook test binary")


def capture(output, linux):
    safe.directory(output, fresh=True)
    path = output / "evidence"
    validate_output_path(path)
    output.mkdir(exist_ok=False)
    safe.directory(path, fresh=True)
    evidence = verbatim_windows_path(str(path)) if os.name == "nt" else str(path)
    env = {**os.environ, "KLE_TAB_GROUP_EVIDENCE_DIR": evidence}
    prefix = ["xvfb-run", "--auto-servernum", "--server-args=-screen 0 1280x1024x24"] if linux else []
    command = [*prefix, *TEST_CMD]
    listed = subprocess.check_output([*command, "--list"], cwd=inputs.ROOT, env=env, text=True)
    require_one_test(listed)
    subprocess.run([*command, "--test-threads=1"], cwd=inputs.ROOT, env=env, check=True)
    safe.check_output(output, captured=True)


def verify_bindings(evidence, plan, record, args, identity):
    artifact = ["--artifact-dir", str(evidence)]
    inputs.closure("validate-functional-frames", *artifact)
    for operation in ("emit", "verify"):
        inputs.closure("functional-source-binding", *artifact, "--operation", operation)
    inputs.closure("emit-host-effect-binding", *args, *artifact, "--plan", str(plan),
                   "--leaf-id", identity["expected_leaf_id"], "--output", str(record))
    inputs.closure("validate-host-effect-binding", *args, *artifact, "--plan", str(plan),
                   "--record", str(record))


def verify_archive(output, identity):
    evidence = output / "evidence"
    plan, record = output / "host-effect-plan.json", output / "host-effect.json"
    safe.check_output(output)
    require(all(path.is_file() and not path.is_symlink() for path in (plan, record)),
            "unsafe plan or record")
    files = {plan.name: plan.read_bytes(), record.name: record.read_bytes()}
    files.update({f"evidence/{name}": raw for name, raw in safe.flat_files(evidence).items()})
    host_effect_join.validate_archive_shape(files)
    binding = strict_json(files[record.name])
    require(binding["schema"] == "kle.host-effect-binding-diagnostic.v2" and
            binding["host_effect_plan_sha256"] == inputs.digest(files[plan.name]) and
            binding["leaf_id"] == identity["expected_leaf_id"] and
            binding["source_candidate_fingerprint"] == identity["expected_source_candidate_fingerprint"],
            "verified record does not bind the exact plan bytes and selected collapse identity")
    return record


def verify(output, source_args, profile, run_id, attempt):
    runner = host_effect_github.RUNNERS[profile]
    identity = inputs.select(source_args, runner, run_id)
    safe.check_output(output, captured=True)
    evidence = output / "evidence"
    safe.flat_files(evidence)
    plan, record = output / "host-effect-plan.json", output / "host-effect.json"
    args = inputs.profile_args(source_args, runner, run_id)
    inputs.closure("emit-host-effect-plan", *args, "--output", str(plan))
    verify_bindings(evidence, plan, record, args, identity)
    marker = host_effect_github.producer_marker(inputs.ROOT, verify_archive(output, identity))
    with Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="utf-8", newline="\n") as stream:
        stream.write(f"{profile}={run_id}:{attempt}:{identity['expected_source_candidate_fingerprint']}\n")
    print(marker, flush=True)


def prepare_source(source, run_id, attempt, candidate, operation):
    files = download_from_outputs(run_id, attempt, candidate)
    if operation == "capture":
        safe.create_files(source, files)
    else:
        require(safe.flat_files(source) == files, "local source differs from authenticated raw ZIP")
    return inputs.input_args(source)


def execute(operation, profile, run_id, attempt, candidate, workspace):
    source, output = safe.roots(workspace, run_id, attempt)
    if operation == "capture":
        safe.directory(source, fresh=True)
        safe.directory(output, fresh=True)
    source_args = prepare_source(source, run_id, attempt, candidate, operation)
    if operation == "capture":
        inputs.select(source_args, host_effect_github.RUNNERS[profile], run_id)
        capture(output, profile == "linux")
    else:
        verify(output, source_args, profile, run_id, attempt)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("operation", choices=("capture", "verify"))
    operation = parser.parse_args().operation
    profile = os.environ["KLE_HOST_EFFECT_PROFILE"]
    require(profile in host_effect_github.RUNNERS, "unexpected hosted profile")
    run_id = decimal(os.environ["GITHUB_RUN_ID"])
    attempt = decimal(os.environ["GITHUB_RUN_ATTEMPT"])
    workspace = os.environ["GITHUB_WORKSPACE"]
    checkout = safe.directory(safe.workspace(workspace) / "katana-language-editor")
    require(checkout == inputs.ROOT, "producer checkout is not the fixed workspace child")
    candidate = inputs.git("rev-parse", "HEAD").decode("ascii").strip()
    execute(operation, profile, run_id, attempt, candidate, workspace)


if __name__ == "__main__":
    main()
