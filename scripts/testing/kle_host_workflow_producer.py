"""Capture and verify one hosted synthetic Storybook component diagnostic."""

import argparse
import os
import subprocess
from pathlib import Path

import kle_host_workflow_fs as safe
from kle_host_workflow_source import download_from_outputs

import host_effect_github
import kle_host_workflow_inputs as inputs
from d2_native.contract import decimal, require, strict_json
from prepare_tab_group_media_evidence import validate_output_path, verbatim_windows_path
from kle_host_capture_contract import (
    COLLAPSE_TEST, UNGROUP_TEST, TRANSFER_TEST, POSITION_TEST, TEST_CMD,
    _TEST_PREFIX, _TEST_FLAGS, _POSITION_FORMAT, _CAPTURE_CLAIMS, _GENERATED_EVIDENCE,
    _capture_mode, _drag_config, capture_environment, captured_media, evidence_format,
    require_one_test,
)
from kle_host_capture_provenance import (
    _require_capture_provenance_context, capture_provenance_path, expected_capture_provenance,
    stage_upload, verify_capture_provenance, write_capture_provenance,
)


def capture(output, linux, *, profile=None, run_id=None, attempt=None, candidate=None,
            identity=None):
    archive_format = evidence_format()
    config = _drag_config(archive_format)
    if config:
        _require_capture_provenance_context(profile, run_id, attempt, candidate, identity)
    ungroup = archive_format == host_effect_github.UNGROUP_FORMAT
    transfer = archive_format == host_effect_github.TRANSFER_FORMAT
    position = archive_format == _POSITION_FORMAT
    collapse_document = archive_format == host_effect_github.DOCUMENT_FORMAT
    safe.directory(output, fresh=True)
    path = output / "evidence"
    validate_output_path(path)
    env = capture_environment(output, path, collapse_document, ungroup=ungroup,
                              transfer=transfer, position=position)
    output.mkdir(exist_ok=False)
    safe.directory(path, fresh=True)
    prefix = ["xvfb-run", "--auto-servernum", "--server-args=-screen 0 1280x1024x24"] if linux else []
    test = config["test"] if config else COLLAPSE_TEST
    test_cmd = [*_TEST_PREFIX, test, *_TEST_FLAGS]
    command = [*prefix, *test_cmd]
    listed = subprocess.check_output([*command, "--list"], cwd=inputs.ROOT, env=env, text=True)
    if config:
        require_one_test(listed, ungroup=ungroup, transfer=transfer, position=position)
    else:
        require_one_test(listed)
    subprocess.run([*command, "--test-threads=1"], cwd=inputs.ROOT, env=env, check=True)
    safe.check_output(output, captured=True)
    if config:
        media = captured_media(path, ungroup=ungroup, transfer=transfer, position=position)
        write_capture_provenance(output, profile, run_id, attempt, candidate, archive_format,
                                 identity, media)
    if collapse_document:
        safe.read_document_capture(output)

def verify_bindings(evidence, plan, record, args, identity):
    artifact = ["--artifact-dir", str(evidence)]
    inputs.closure("validate-functional-frames", *artifact)
    for operation in ("emit", "verify"):
        inputs.closure("functional-source-binding", *artifact, "--operation", operation)
    inputs.closure("emit-host-effect-binding", *args, *artifact, "--plan", str(plan),
                   "--leaf-id", identity["expected_leaf_id"], "--output", str(record))
    inputs.closure("validate-host-effect-binding", *args, *artifact, "--plan", str(plan),
                   "--record", str(record))


def verify_archive(output, identity, *, collapse_document=False, ungroup=False, transfer=False,
                   position=False, provenance_context=None):
    config = _capture_mode(ungroup=ungroup, transfer=transfer, position=position)
    evidence = output / "evidence"
    plan, record = output / "host-effect-plan.json", output / "host-effect.json"
    safe.check_output(output)
    require(all(path.is_file() and not path.is_symlink() for path in (plan, record)),
            "unsafe plan or record")
    files = {plan.name: plan.read_bytes(), record.name: record.read_bytes()}
    files.update(captured_media(evidence, ungroup=ungroup, transfer=transfer, position=position,
                                reject_generated=False))
    binding = strict_json(files[record.name])
    require(binding["schema"] == "kle.host-effect-binding-diagnostic.v2" and
            binding["host_effect_plan_sha256"] == inputs.digest(files[plan.name]) and
            binding["leaf_id"] == identity["expected_leaf_id"] and
            binding["source_candidate_fingerprint"] == identity["expected_source_candidate_fingerprint"],
            "verified record does not bind the exact plan bytes and selected identity")
    if config:
        require(provenance_context is not None, "missing tab capture provenance context")
        profile, run_id, attempt, candidate, archive_format = provenance_context
        verify_capture_provenance(output, profile, run_id, attempt, candidate, archive_format,
                                  identity, {name: raw for name, raw in files.items()
                                             if name.startswith("evidence/") and
                                             name != f"evidence/{_GENERATED_EVIDENCE}"})
    upload = stage_upload(output, files, collapse_document=collapse_document, ungroup=ungroup,
                          transfer=transfer, position=position)
    return upload / record.name

def _select_identity(source_args, runner, run_id, archive_format):
    config = _drag_config(archive_format)
    if config:
        return inputs.select(source_args, runner, run_id, case=config["case"])
    return inputs.select(source_args, runner, run_id)


def verify(output, source_args, profile, run_id, attempt, candidate=None):
    archive_format = evidence_format()
    collapse_document = archive_format == host_effect_github.DOCUMENT_FORMAT
    transfer = archive_format == host_effect_github.TRANSFER_FORMAT
    position = archive_format == _POSITION_FORMAT
    runner = host_effect_github.RUNNERS[profile]
    identity = _select_identity(source_args, runner, run_id, archive_format)
    safe.check_output(output, captured=True)
    evidence = output / "evidence"
    if _drag_config(archive_format):
        require(candidate is not None, "tab capture provenance candidate is required")
        ungroup = archive_format == host_effect_github.UNGROUP_FORMAT
        media = captured_media(evidence, ungroup=ungroup, transfer=transfer, position=position)
        verify_capture_provenance(output, profile, run_id, attempt, candidate, archive_format,
                                  identity, media)
    else:
        safe.flat_files(evidence)
    plan, record = output / "host-effect-plan.json", output / "host-effect.json"
    args = inputs.profile_args(source_args, runner, run_id)
    inputs.closure("emit-host-effect-plan", *args, "--output", str(plan))
    verify_bindings(evidence, plan, record, args, identity)
    record = verify_archive(
        output, identity, collapse_document=collapse_document,
        ungroup=archive_format == host_effect_github.UNGROUP_FORMAT,
        transfer=transfer,
        position=position,
        provenance_context=(profile, run_id, attempt, candidate, archive_format),
    )
    marker = host_effect_github.producer_marker(inputs.ROOT, record)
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
    archive_format = evidence_format()
    source, output = safe.roots(workspace, run_id, attempt)
    if operation == "capture":
        safe.directory(source, fresh=True)
        safe.directory(output, fresh=True)
    source_args = prepare_source(source, run_id, attempt, candidate, operation)
    if operation == "capture":
        identity = _select_identity(source_args, host_effect_github.RUNNERS[profile], run_id,
                                    archive_format)
        capture(output, profile == "linux", profile=profile, run_id=run_id, attempt=attempt,
                candidate=candidate, identity=identity)
    else:
        verify(output, source_args, profile, run_id, attempt, candidate)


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
