"""Capture and verify one hosted synthetic Storybook component diagnostic."""

import argparse
import json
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
UNGROUP_TEST = ("functional_input::frame::two_stage_tests::tab_group_media::same_slot_ungroup_media::"
                "storybook_actual_same_slot_tab_drag_ungroups_and_emits_three_stage_media")
TRANSFER_TEST = ("functional_input::frame::two_stage_tests::tab_group_media::group_transfer_media::"
                 "storybook_actual_cross_group_tab_drag_emits_three_stage_media")
POSITION_TEST = ("functional_input::frame::two_stage_tests::tab_group_media::different_position_reorder::"
                 "storybook_actual_different_position_drag_out_of_group_moves_second_across_slots")
_TEST_PREFIX = ("cargo", "test", "--locked", "-p", "kle-storybook", "--bin", "kle-storybook")
_TEST_FLAGS = ("--", "--exact")
TEST_CMD = [*_TEST_PREFIX, COLLAPSE_TEST, *_TEST_FLAGS]
_FORMAT_ENV = "KLE_HOST_EFFECT_EVIDENCE_FORMAT"
_COLLAPSE_ENV = "KLE_TAB_GROUP_EVIDENCE_DIR"
_DOCUMENT_ENV = "KLE_TAB_GROUP_DOCUMENT_EVIDENCE_DIR"
_UNGROUP_ENV = "KLE_TAB_GROUP_UNGROUP_EVIDENCE_DIR"
_TRANSFER_ENV = "KLE_TAB_GROUP_TRANSFER_EVIDENCE_DIR"
_POSITION_ENV = "KLE_TAB_GROUP_POSITION_REORDER_EVIDENCE_DIR"
_CAPTURE_CLAIMS = {"collapse-input.claim", "collapse-applied.claim", "collapse-settled.claim"}
_UNGROUP_CLAIMS = {"drag-input.claim", "ungroup-applied.claim", "ungroup-settled.claim"}
_TRANSFER_CLAIMS = {"drag-input.claim", "transfer-applied.claim", "transfer-settled.claim"}
_POSITION_CLAIMS = {"drag-input.claim", "reorder-applied.claim", "reorder-settled.claim"}
_CAPTURE_PROVENANCE_MEMBER = "capture-provenance.json"
_CAPTURE_PROVENANCE_SCHEMA = "kle.host-effect.capture-provenance.v1"
_GENERATED_EVIDENCE = "functional-source-binding.json"
_POSITION_FORMAT = host_effect_github.POSITION_FORMAT
_DRAG_FORMATS = {
    host_effect_github.UNGROUP_FORMAT: dict(case=inputs.UNGROUP_CASE, test=UNGROUP_TEST,
                                            env=_UNGROUP_ENV, claims=_UNGROUP_CLAIMS,
                                            label="same-slot ungroup"),
    host_effect_github.TRANSFER_FORMAT: dict(case=inputs.TRANSFER_CASE, test=TRANSFER_TEST,
                                             env=_TRANSFER_ENV, claims=_TRANSFER_CLAIMS,
                                             label="cross-group transfer"),
    _POSITION_FORMAT: dict(case=inputs.POSITION_CASE, test=POSITION_TEST,
                           env=_POSITION_ENV, claims=_POSITION_CLAIMS,
                           label="different-position reorder"),
}


def _drag_config(archive_format):
    return _DRAG_FORMATS.get(archive_format)


def _capture_mode(*, ungroup=False, transfer=False, position=False):
    require(sum((ungroup, transfer, position)) <= 1, "conflicting tab capture modes")
    if position:
        return _DRAG_FORMATS[_POSITION_FORMAT]
    if transfer:
        return _DRAG_FORMATS[host_effect_github.TRANSFER_FORMAT]
    if ungroup:
        return _DRAG_FORMATS[host_effect_github.UNGROUP_FORMAT]
    return None


def evidence_format():
    value = os.environ.get(_FORMAT_ENV, host_effect_github.LEGACY_FORMAT)
    require(value in host_effect_github.FORMAT_STEPS, "unknown host-effect evidence format")
    return value


def require_one_test(listing, *, ungroup=False, transfer=False, position=False):
    config = _capture_mode(ungroup=ungroup, transfer=transfer, position=position)
    test = config["test"] if config else COLLAPSE_TEST
    label = config["label"] if config else "collapse"
    require([line for line in listing.splitlines() if line.strip()] ==
            [f"{test}: test", "1 test, 0 benchmarks"],
            f"expected exactly one {label} test in the Storybook test binary")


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


def capture_environment(output, evidence, collapse_document, *, ungroup=False, transfer=False,
                        position=False):
    config = _capture_mode(ungroup=ungroup, transfer=transfer, position=position)
    require(not (config and collapse_document), "conflicting capture formats")
    env = dict(os.environ)
    for name in (_COLLAPSE_ENV, _DOCUMENT_ENV, _UNGROUP_ENV, _TRANSFER_ENV, _POSITION_ENV):
        env.pop(name, None)
    native = verbatim_windows_path if os.name == "nt" else str
    selected = config["env"] if config else _COLLAPSE_ENV
    env[selected] = native(str(evidence))
    if collapse_document:
        document = safe.document_capture_directory(output, fresh=True)
        validate_output_path(document)
        env[_DOCUMENT_ENV] = native(str(document))
    return env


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


def captured_media(evidence, *, ungroup=False, transfer=False, position=False,
                   reject_generated=True):
    config = _capture_mode(ungroup=ungroup, transfer=transfer, position=position)
    files = safe.flat_files(evidence)
    if config and reject_generated:
        require(_GENERATED_EVIDENCE not in files,
                "generated evidence present during capture")
    claims = config["claims"] if config else _CAPTURE_CLAIMS
    require({name for name in files if name.endswith(".claim")} == claims and
            all(files[name] == b"" for name in claims), "invalid capture claim set")
    return {f"evidence/{name}": raw for name, raw in files.items() if name not in claims}


def capture_provenance_path(output):
    return output.with_name(f"{output.name}-capture-provenance")


def expected_capture_provenance(profile, run_id, attempt, candidate, archive_format, identity,
                                media):
    return {
        "schema": _CAPTURE_PROVENANCE_SCHEMA,
        "profile": profile,
        "run_id": run_id,
        "attempt": attempt,
        "candidate": candidate,
        "archive_format": archive_format,
        "selection": identity,
        "media": {name: inputs.digest(raw) for name, raw in sorted(media.items())},
    }


def write_capture_provenance(output, profile, run_id, attempt, candidate, archive_format,
                             identity, media):
    value = expected_capture_provenance(profile, run_id, attempt, candidate, archive_format,
                                        identity, media)
    raw = json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=True).encode()
    safe.create_files(capture_provenance_path(output), {_CAPTURE_PROVENANCE_MEMBER: raw})


def verify_capture_provenance(output, profile, run_id, attempt, candidate, archive_format,
                              identity, media):
    path = capture_provenance_path(output)
    files = safe.flat_files(path)
    require(set(files) == {_CAPTURE_PROVENANCE_MEMBER},
            "captured same-slot provenance is not exact")
    expected = expected_capture_provenance(profile, run_id, attempt, candidate, archive_format,
                                           identity, media)
    expected_raw = json.dumps(expected, sort_keys=True, separators=(",", ":"),
                              ensure_ascii=True).encode()
    require(files[_CAPTURE_PROVENANCE_MEMBER] == expected_raw,
            "captured same-slot provenance mismatch")


def _require_capture_provenance_context(profile, run_id, attempt, candidate, identity):
    require(all(value is not None for value in (profile, run_id, attempt, candidate, identity)),
            "tab capture provenance context is required")


def stage_upload(output, files, *, collapse_document, ungroup=False, transfer=False,
                 position=False):
    import host_effect_collapse_document

    config = _capture_mode(ungroup=ungroup, transfer=transfer, position=position)
    require(not (config and collapse_document), "conflicting archive formats")
    if config:
        archive_format = (_POSITION_FORMAT if position else
                          host_effect_github.TRANSFER_FORMAT if transfer else
                          host_effect_github.UNGROUP_FORMAT)
        host_effect_join.validate_archive_shape(files, archive_format=archive_format)
    else:
        host_effect_join.validate_archive_shape(files)
    top = {name: raw for name, raw in files.items() if not name.startswith("evidence/")}
    media = {name.removeprefix("evidence/"): raw for name, raw in files.items() if name.startswith("evidence/")}
    if collapse_document:
        raw = safe.read_document_capture(output)
        host_effect_collapse_document.verify(raw, files)
        top[host_effect_github.DOCUMENT_MEMBER] = raw
    # WHY: 採取中のclaimを保持したまま、認められたメンバーだけをアップロードする。
    upload = output.with_name(f"{output.name}-upload")
    safe.create_files(upload, top)
    safe.create_files(upload / "evidence", media)
    safe.check_output(upload, collapse_document=collapse_document)
    return upload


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
