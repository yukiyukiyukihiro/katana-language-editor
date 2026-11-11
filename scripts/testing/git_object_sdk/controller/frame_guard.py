#!/usr/bin/env python3
"""Fail-closed static-frame and generated-output seal checks."""

import argparse
from contextlib import contextmanager
import hashlib
import importlib.util
import json
import math
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import time
import uuid

CONTROLLERS = (
    "prepare.sh", "launch.sh", "run.sh", "stages.sh", "phase.sh",
    "measure.py", "source_freeze.py", "owned_control.py", "anchor.sh",
)
ENGINE = Path("scripts/testing/git_object_sdk")
CONTRACT_FILE = "stack-v3.json"
MANIFEST_FILE = "manifests-v2.sha256"
FRAME_INPUTS = ("before.toml", "after.toml", "baseline.json", "parent-observation.json", "sdk-pin-selection.json")
LEGACY_REQUIRED = (
    "tmp/acceptance/locked-history-metadata-20261021/manifests-source.sha256", "Cargo.lock",
    "tools/katana-authoring-oracle/Cargo.lock", "tools/katana-authoring-oracle/history/Cargo.lock",
    "tools/katana-authoring-oracle/history-locked/Cargo.lock", "tools/katana-authoring-oracle/formatting-reference/Cargo.lock",
    "tmp/acceptance/git-object-authority-design-20261021/metadata-stage.sh",
    "tmp/acceptance/git-object-authority-design-20261021/audit-sdk-metadata.py",
    "tmp/acceptance/git-object-authority-design-20261021/audit-sdk-metadata-evidence.py",
    "tmp/acceptance/git-object-authority-design-20261021/test_sdk_metadata.py",
    "tmp/acceptance/git-object-authority-design-20261021/registry-evidence.json",
    "tmp/acceptance/git-object-authority-design-20261021/gix-hash-index.jsonl",
    "tmp/acceptance/git-object-authority-design-20261021/gix-object-index.jsonl",
    "tmp/acceptance/git-object-authority-design-20261021/gix-odb-index.jsonl",
    "tmp/acceptance/git-object-authority-design-20261021/gix-pack-index.jsonl",
    "tmp/acceptance/git-object-authority-design-20261021/gix-hash-0.28.0.crate",
    "tmp/acceptance/git-object-authority-design-20261021/gix-object-0.66.0.crate",
    "tmp/acceptance/git-object-authority-design-20261021/gix-odb-0.86.0.crate",
    "tmp/acceptance/git-object-authority-design-20261021/gix-pack-0.76.0.crate",
)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def canonical_sha(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def regular(path):
    path = Path(os.path.abspath(path))
    for parent in (path, *path.parents):
        if parent.is_symlink():
            raise ValueError(f"symlink path forbidden: {parent}")
    if not path.is_file():
        raise ValueError(f"required regular file missing: {path}")
    return path


def require_actual_engine(repo):
    path = Path(os.path.abspath(repo / ENGINE))
    for parent in (path, *path.parents):
        if parent.is_symlink():
            raise ValueError(f"symlink engine path forbidden: {parent}")
    if not path.is_dir() or path.is_symlink():
        raise ValueError("adopted stable SDK engine is missing")
    return path


def expected_paths(frame, repo):
    engine = require_actual_engine(repo)
    package = engine
    paths = {f"frame/{name}": frame / name for name in FRAME_INPUTS}
    paths["controller/frame_guard.py"] = frame / "controller/frame_guard.py"
    paths.update({f"legacy/{relative}": repo / relative for relative in LEGACY_REQUIRED})
    for name in CONTROLLERS:
        paths[f"frame/controller/{name}"] = frame / "controller" / name
    for path in sorted(package.rglob("*")):
        if path.is_symlink():
            raise ValueError(f"symlink source path forbidden: {path}")
        if path.is_file() and path.suffix == ".py":
            paths[path.relative_to(repo).as_posix()] = path
    for path in sorted((package / "contracts").rglob("*")):
        if path.is_symlink():
            raise ValueError(f"symlink source path forbidden: {path}")
        if path.is_file():
            paths[path.relative_to(repo).as_posix()] = path
    resources = package / "test_resources"
    for relative in ("actual-frame/metadata.json", "v2-negative-control/audit_core.py",
                     "v2-negative-control/generation.py", "provenance.json"):
        path = regular(resources / relative)
        paths[path.relative_to(repo).as_posix()] = path
    for path in sorted(resources.rglob("*")):
        if path.is_symlink():
            raise ValueError(f"symlink source path forbidden: {path}")
        if path.is_file():
            paths[path.relative_to(repo).as_posix()] = path
    manifest_list = regular(package / "contracts" / MANIFEST_FILE)
    manifest_lines = manifest_list.read_text(encoding="utf-8").splitlines()
    entries = []
    for line in manifest_lines:
        checksum, relative = line.split(maxsplit=1)
        if not re.fullmatch(r"[0-9a-f]{64}", checksum):
            raise ValueError("malformed fixed source17 entry")
        entries.append(relative)
        paths[relative] = repo / relative
    if len(entries) != 17 or len(set(entries)) != 17:
        raise ValueError("fixed source17 must contain 17 unique paths")
    return paths


def require_actual_lock_receipt(baseline):
    checksum = baseline.get("lock_sha256")
    if not isinstance(checksum, str) or not re.fullmatch(r"[0-9a-f]{64}", checksum):
        raise ValueError("actual before-lock receipt is pending")


def require_controller_set(controller_files):
    required = {f"controller/{name}" for name in (*CONTROLLERS, "frame_guard.py")}
    if not isinstance(controller_files, dict) or set(controller_files) != required:
        raise ValueError("current controller set incomplete")


def require_niceness(value):
    if type(value) is not int or value < 19:
        raise ValueError("self niceness must be known and at least 19")


def start_if_low_priority(value, start):
    require_niceness(value)
    return start()


def require_parent_observation(observation, before_sha, frame_id):
    if (observation.get("observation_kind") != "parent_assistant_tool_observation"
            or observation.get("recorded") is not True or observation.get("before_sha256") != before_sha
            or observation.get("frame_id") != frame_id):
        raise ValueError("actual before-lock parent observation is missing or mismatched")


def require_pin_selection(selection, frame_id, targets):
    if (selection.get("observation_kind") != "parent_assistant_tool_observation"
            or selection.get("selection") != "adopted" or selection.get("frame_id") != frame_id
            or selection.get("target") not in targets):
        raise ValueError("parent SDK pin selection is pending or outside fixed targets")


def require_same_snapshot(expected, current):
    if current != expected:
        raise ValueError("fresh frame changed since controller start")


def verify_live_controller(frame):
    candidate = frame.parent / "controller"
    for name in (*CONTROLLERS, "frame_guard.py"):
        if digest(regular(candidate / name)) != digest(regular(frame / "controller" / name)):
            raise ValueError(f"executed controller differs from frozen copy: {name}")


OWNER_TEST_NAME = "workspace_owner::tests::transitions::create_group_with_members_opens_first_and_queues_the_rest"
OWNER_STAGE_LOG_LIMIT = 128 * 1024 * 1024


def verify_owner_stage_log(log_path):
    path = regular(log_path)
    with path.open("rb") as stream:
        raw = stream.read(OWNER_STAGE_LOG_LIMIT + 1)
    if len(raw) > OWNER_STAGE_LOG_LIMIT:
        raise ValueError("owner stage log exceeds bounded read limit")
    text = raw.decode("utf-8")
    lines = text.splitlines()
    if sum(line == "running 1 test" for line in lines) != 1:
        raise ValueError("owner stage must report exactly one running test")
    if sum(line == f"test {OWNER_TEST_NAME} ... ok" for line in lines) != 1:
        raise ValueError("owner stage expected test did not pass exactly once")
    if sum(bool(re.fullmatch(r"test .* \.\.\. (?:ok|FAILED|ignored)", line)) for line in lines) != 1:
        raise ValueError("owner stage must report exactly one test result")
    summaries = [line for line in lines if line.startswith("test result:")]
    pattern = (r"test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; "
               r"(0|[1-9][0-9]*) filtered out; finished in "
               r"(0|[1-9][0-9]*)(?:\.([0-9]+))?s")
    match = re.fullmatch(pattern, summaries[0]) if len(summaries) == 1 else None
    if match is None:
        raise ValueError("owner stage summary is not exactly one passing test")
    elapsed = float(match.group(2) + ("." + match.group(3) if match.group(3) else ""))
    if not math.isfinite(elapsed):
        raise ValueError("owner stage summary has non-finite elapsed time")


def verify_owner_stage(frame, repo, log_path):
    verify(frame, repo)
    verify_owner_stage_log(log_path)


def verify(frame, repo):
    frame = regular(frame / "freeze.json").parent
    repo = regular(repo / "Cargo.toml").parent
    verify_live_controller(frame)
    freeze = json.loads((frame / "freeze.json").read_text(encoding="utf-8"))
    if freeze.get("schema") != "kle-sdk-freeze-v1":
        raise ValueError("freeze schema mismatch")
    actual = expected_paths(frame, repo)
    expected = freeze.get("source_files")
    if not isinstance(expected, dict) or set(expected) != set(actual):
        raise ValueError("required source/input set mismatch")
    for key, path in actual.items():
        if digest(regular(path)) != expected[key]:
            raise ValueError(f"source/input SHA mismatch: {key}")
    controllers = freeze.get("controller_files")
    require_controller_set(controllers)
    for name in (*CONTROLLERS, "frame_guard.py"):
        key = f"controller/{name}"
        if digest(regular(frame / key)) != controllers[key]:
            raise ValueError(f"current controller SHA mismatch: {key}")
    baseline = json.loads((frame / "baseline.json").read_text(encoding="utf-8"))
    observation = json.loads((frame / "parent-observation.json").read_text(encoding="utf-8"))
    selection = json.loads((frame / "sdk-pin-selection.json").read_text(encoding="utf-8"))
    for value in (baseline, observation, selection):
        if value.get("frame_id") != freeze.get("frame_id"):
            raise ValueError("parent observation/baseline frame identity mismatch")
    require_actual_lock_receipt(baseline)
    before_sha = digest(regular(frame / "before.toml"))
    if digest(regular(repo / "Cargo.lock")) != digest(regular(frame / "after.toml")):
        raise ValueError("actual Cargo.lock differs from parent-supplied after lock")
    data = json.loads(regular(require_actual_engine(repo) / "contracts" / CONTRACT_FILE).read_text(encoding="utf-8"))
    if baseline.get("schema") != "kle-sdk-baseline-v1" or baseline.get("lock_sha256") != before_sha:
        raise ValueError("baseline does not identify the saved actual before lock")
    require_parent_observation(observation, before_sha, freeze.get("frame_id"))
    require_pin_selection(selection, freeze.get("frame_id"), data["targets"])
    if freeze.get("source17") != data["manifest17_after"]:
        raise ValueError("source17 freeze differs from fixed engine data")
    actual["frame/freeze.json"] = frame / "freeze.json"
    return {key: digest(regular(path)) for key, path in actual.items()}


def seal_frame(frame, repo):
    frame = regular(frame / "before.toml").parent
    repo = regular(repo / "Cargo.toml").parent
    require_actual_engine(repo)
    paths = expected_paths(frame, repo)
    for path in paths.values():
        regular(path)
    baseline = json.loads((frame / "baseline.json").read_text(encoding="utf-8"))
    observation = json.loads((frame / "parent-observation.json").read_text(encoding="utf-8"))
    selection = json.loads((frame / "sdk-pin-selection.json").read_text(encoding="utf-8"))
    before_sha = digest(regular(frame / "before.toml"))
    require_actual_lock_receipt(baseline)
    if baseline.get("lock_sha256") != before_sha:
        raise ValueError("parent baseline does not identify actual saved before lock")
    if len({baseline.get("frame_id"), observation.get("frame_id"), selection.get("frame_id")}) != 1:
        raise ValueError("parent observation, baseline, and pin selection frame IDs differ")
    if digest(regular(repo / "Cargo.lock")) != digest(regular(frame / "after.toml")):
        raise ValueError("actual Cargo.lock differs from parent-supplied after lock")
    verify_live_controller(frame)
    source_files = {key: digest(regular(path)) for key, path in paths.items()}
    package = require_actual_engine(repo)
    fixed_data = json.loads(regular(package / "contracts" / CONTRACT_FILE).read_text(encoding="utf-8"))
    require_parent_observation(observation, before_sha, baseline.get("frame_id"))
    require_pin_selection(selection, baseline.get("frame_id"), fixed_data["targets"])
    for relative, checksum in fixed_data["manifest17_after"].items():
        if source_files.get(relative) != checksum:
            raise ValueError(f"source17 differs from fixed contract: {relative}")
    freeze = {"schema": "kle-sdk-freeze-v1", "frame_id": observation["frame_id"],
              "source17": fixed_data["manifest17_after"], "source_files": source_files,
              "controller_files": {f"controller/{name}": digest(regular(frame / "controller" / name)) for name in (*CONTROLLERS, "frame_guard.py")}}
    with (frame / "freeze.json").open("x", encoding="utf-8") as stream:
        stream.write(json.dumps(freeze, sort_keys=True, indent=2) + "\n")


def record_command_output(frame, result, role="target"):
    prefix = "metadata-command" if role == "target" else "metadata-full-command"
    with (frame / (prefix + ".stderr.log")).open("xb") as stream:
        stream.write(result.stderr)
    if result.returncode != 0:
        with (frame / (prefix + ".failed.stdout.log")).open("xb") as stream:
            stream.write(result.stdout)


def generation_contract(repo):
    path = regular(require_actual_engine(repo) / "generation.py")
    spec = importlib.util.spec_from_file_location("kle_sdk_generation_contract", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def consume_attempt(frame, repo):
    run_id = uuid.uuid4().hex
    value = {"frame": str(frame), "repo": str(repo), "state": "consumed", "run_id": run_id}
    with (frame / "generation-attempt-consumed.json").open("x", encoding="utf-8") as stream:
        json.dump(value, stream, sort_keys=True)
    return run_id


def verify_consumed_attempt(frame, repo, generation):
    path = regular(frame / "generation-attempt-consumed.json")
    value = generation_contract(repo).load(path)
    expected = {"frame": str(frame), "repo": str(repo), "state": "consumed", "run_id": generation["run_id"]}
    if value != expected or not re.fullmatch(r"[0-9a-f]{32}", generation["run_id"]):
        raise ValueError("generation attempt marker/run binding disagreement")
    return digest(path)


def generate_metadata(frame, repo):
    require_niceness(os.getpriority(os.PRIO_PROCESS, 0))
    frame = regular(frame / "before.toml").parent
    repo = regular(repo / "Cargo.toml").parent
    shared = generation_contract(repo)
    shared.bound_controller_root(repo, frame)
    marker = shared.load(regular(frame / "generation-attempt-consumed.json"))
    run_id = marker["run_id"]
    verify_consumed_attempt(frame, repo, {"run_id": run_id})
    with (frame / "metadata-generation-started.json").open("x", encoding="utf-8") as stream:
        json.dump({"run_id": run_id, "state": "started-once"}, stream, sort_keys=True)
    snapshot = verify(frame, repo)
    if digest(regular(repo / "Cargo.lock")) != digest(regular(frame / "after.toml")):
        raise ValueError("actual Cargo.lock differs from the parent-supplied after lock")
    for name in ("metadata-full.json", "metadata.json", "generation.json", "target-cfg.txt", "cargo-context.json", "cfg-failure.json"):
        if os.path.lexists(frame / name):
            raise ValueError(f"metadata output already exists: {name}")
    selection = shared.load(regular(frame / "sdk-pin-selection.json"))
    package = require_actual_engine(repo)
    data = json.loads(regular(package / "contracts" / CONTRACT_FILE).read_text(encoding="utf-8"))
    target = selection.get("target")
    if selection.get("selection") != "adopted" or target not in data["targets"]:
        raise ValueError("parent SDK pin selection is pending or outside fixed targets")
    freeze = shared.load(regular(frame / "freeze.json"))
    require_pin_selection(selection, freeze["frame_id"], data["targets"])
    common = {"frame_id": selection["frame_id"], "run_id": run_id,
              "cwd": str(repo.resolve()), "toolchain": shared.TOOLCHAIN,
              "target": target, "locked": True,
              "before_sha256": digest(frame / "before.toml"), "after_sha256": digest(frame / "after.toml"),
              "contract_sha256": digest(package / "contracts" / CONTRACT_FILE),
              "source17_sha256": canonical_sha(data["manifest17_after"]),
              "freeze_sha256": digest(frame / "freeze.json"),
              "selection_sha256": digest(frame / "sdk-pin-selection.json")}
    binding = shared.context_binding(common, frame)
    context = shared.bind_context(shared.cargo_context(repo, os.environ), binding)
    with (frame / shared.CONTEXT_OUTPUT).open("x") as stream:
        stream.write(json.dumps(context, sort_keys=True))
    shared.require_context(context, binding)
    toolchain_result = subprocess.run(["rustc", "--version", "--verbose"], cwd=repo,
                                      stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False, text=True)
    match = re.search(r"^release: (\d+\.\d+\.\d+)$", toolchain_result.stdout, re.MULTILINE)
    if toolchain_result.returncode or not match or match.group(1) != shared.TOOLCHAIN:
        raise ValueError("actual Rust toolchain observation failed")
    common["context_sha256"] = digest(frame / shared.CONTEXT_OUTPUT)
    require_same_snapshot(snapshot, verify(frame, repo))
    require_same_snapshot(context, shared.bind_context(shared.cargo_context(repo, os.environ), binding))
    cfg_command = shared.cfg_command(target)
    cfg_result = subprocess.run(cfg_command, cwd=repo, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
    with (frame / "target-cfg.stderr.log").open("xb") as stream:
        stream.write(cfg_result.stderr)
    cfg_record = {**common, "command": cfg_command, "output": shared.CFG_OUTPUT, "exit_code": cfg_result.returncode,
                  "cfg_sha256": hashlib.sha256(cfg_result.stdout).hexdigest()}
    if cfg_result.returncode != 0:
        with (frame / "target-cfg.failed.stdout.log").open("xb") as stream:
            stream.write(cfg_result.stdout)
        with (frame / "cfg-failure.json").open("x") as stream:
            json.dump(cfg_record, stream, sort_keys=True)
        raise ValueError("actual rustc target cfg observation failed")
    with (frame / shared.CFG_OUTPUT).open("xb") as stream:
        stream.write(cfg_result.stdout)
    shared.cfg_facts(cfg_result.stdout.decode("utf-8"))
    common["cfg_sha256"] = digest(frame / shared.CFG_OUTPUT)
    require_same_snapshot(snapshot, verify(frame, repo))
    require_same_snapshot(context, shared.bind_context(shared.cargo_context(repo, os.environ), binding))
    records = {}
    for role, filename in shared.OUTPUTS.items():
        require_same_snapshot(snapshot, verify(frame, repo))
        require_same_snapshot(context, shared.bind_context(shared.cargo_context(repo, os.environ), binding))
        require_same_snapshot(common["cfg_sha256"], digest(frame / shared.CFG_OUTPUT))
        command = shared.commands(target)[role]
        result = subprocess.run(command, cwd=repo, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
        record_command_output(frame, result, role)
        record = {**common, "role": role, "output": filename, "command": command, "exit_code": result.returncode}
        if result.returncode == 0:
            with (frame / filename).open("xb") as stream:
                stream.write(result.stdout)
            record["metadata_sha256"] = digest(frame / filename)
        records[role] = record
        require_same_snapshot(snapshot, verify(frame, repo))
        require_same_snapshot(context, shared.bind_context(shared.cargo_context(repo, os.environ), binding))
        require_same_snapshot(common["cfg_sha256"], digest(frame / shared.CFG_OUTPUT))
    target_record = records["target"]
    receipt = {**common, "schema": shared.SCHEMA, "graphs": records, "cfg": cfg_record,
               "command": target_record["command"], "exit_code": target_record["exit_code"],
               "metadata_sha256": target_record.get("metadata_sha256")}
    with (frame / "generation.json").open("x", encoding="utf-8") as stream:
        stream.write(json.dumps(receipt, sort_keys=True, indent=2) + "\n")
    if any(record["exit_code"] != 0 for record in records.values()):
        raise ValueError("dual cargo metadata generation failed; both exits are recorded")
    shared.validate(receipt, frame, repo, data, common["contract_sha256"], freeze, selection)


def output_values(frame, repo):
    frame = regular(frame / "before.toml").parent
    repo = regular(repo / "Cargo.toml").parent
    shared = generation_contract(repo)
    generation = shared.load(regular(frame / "generation.json"))
    attempt_sha = verify_consumed_attempt(frame, repo, generation)
    for name in (*shared.OUTPUTS.values(), shared.CFG_OUTPUT, shared.CONTEXT_OUTPUT, "freeze.json", "sdk-pin-selection.json"):
        regular(frame / name)
    package = require_actual_engine(repo)
    data = json.loads(regular(package / "contracts" / CONTRACT_FILE).read_text(encoding="utf-8"))
    shared.validate(generation, frame, repo, data, digest(package / "contracts" / CONTRACT_FILE),
                    shared.load(frame / "freeze.json"), shared.load(frame / "sdk-pin-selection.json"))
    if digest(regular(repo / "Cargo.lock")) != digest(regular(frame / "after.toml")):
        raise ValueError("actual Cargo.lock differs from sealed after lock")
    return {"attempt_sha256": attempt_sha, "metadata_sha256": digest(frame / "metadata.json"),
            "cfg_sha256": digest(frame / shared.CFG_OUTPUT), "context_sha256": digest(frame / shared.CONTEXT_OUTPUT),
            "metadata_full_sha256": digest(frame / "metadata-full.json"),
            "generation_sha256": digest(frame / "generation.json"),
            "freeze_sha256": digest(frame / "freeze.json"),
            "selection_sha256": digest(frame / "sdk-pin-selection.json"),
            "before_sha256": digest(frame / "before.toml"), "after_sha256": digest(frame / "after.toml")}


def seal_output(frame, repo, output):
    value = output_values(frame, repo)
    with Path(output).open("x", encoding="utf-8") as stream:
        stream.write(json.dumps(value, sort_keys=True, indent=2) + "\n")


def verify_output(frame, repo, output):
    expected = generation_contract(repo).load(regular(output))
    require_same_snapshot(expected, output_values(frame, repo))


def fixed_acceptance(frame, repo):
    verify(frame, repo)
    package = require_actual_engine(repo)
    # 任意 module/path は入口へ渡さず、元 freeze の SDK package だけを import する。
    sys.path.insert(0, str(repo))
    from scripts.testing.git_object_sdk import acceptance
    if Path(acceptance.__file__).parent != package:
        raise ValueError("acceptance resolved outside adopted fixed SDK")
    acceptance.fixed(frame)
    return acceptance


def publish_resource(frame, repo):
    fixed_acceptance(frame, repo)
    from scripts.testing.git_object_sdk import msrv_adapter
    msrv_adapter.publish_resource(frame)


def watcher_budget():
    # 新しい gtimeout group を作らず、watcher 補助処理自体の有限予算を守る。
    def expired(number, frame):
        raise TimeoutError("watcher receipt helper exceeded one-second budget")
    signal.signal(signal.SIGALRM, expired)
    signal.setitimer(signal.ITIMER_REAL, 1)


@contextmanager
def owned_dispatch_budget():
    def expired(_number, _frame):
        raise TimeoutError("owned dispatch exceeded one-second budget; pending, no signal authority")

    previous_handler = signal.getsignal(signal.SIGALRM)
    observed = time.monotonic()
    previous_timer = signal.getitimer(signal.ITIMER_REAL)
    previous_deadline = observed + previous_timer[0] if previous_timer[0] else None
    deadline = observed + 1
    if previous_deadline is not None:
        deadline = min(deadline, previous_deadline)
        if previous_deadline <= time.monotonic():
            raise TimeoutError("existing watcher budget expired before owned dispatch")

    handler_attempted = False
    timer_attempted = False
    try:
        handler_attempted = True
        signal.signal(signal.SIGALRM, expired)
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise TimeoutError("owned dispatch deadline expired before timer setup")
        timer_attempted = True
        signal.setitimer(signal.ITIMER_REAL, remaining)
        if deadline - time.monotonic() <= 0:
            raise TimeoutError("owned dispatch deadline expired during timer setup")
        yield
    finally:
        cleanup_error = None
        if timer_attempted:
            try:
                signal.setitimer(signal.ITIMER_REAL, 0)
            except BaseException as error:
                cleanup_error = error
        if handler_attempted:
            try:
                signal.signal(signal.SIGALRM, previous_handler)
            except BaseException as error:
                cleanup_error = cleanup_error or error
        if timer_attempted and previous_deadline is not None:
            now = time.monotonic()
            restore_deadline = previous_deadline
            if previous_timer[1] and restore_deadline <= now:
                periods = int((now - restore_deadline) / previous_timer[1]) + 1
                restore_deadline += periods * previous_timer[1]
            remaining = restore_deadline - now
            if remaining > 0:
                try:
                    signal.setitimer(signal.ITIMER_REAL, remaining, previous_timer[1])
                except BaseException as error:
                    cleanup_error = cleanup_error or error
        if cleanup_error is not None:
            raise cleanup_error


def main(argv=None):
    arguments = sys.argv[1:] if argv is None else argv
    if arguments == ["check-priority"]:
        start_if_low_priority(os.getpriority(os.PRIO_PROCESS, 0), lambda: None)
        return
    parser = argparse.ArgumentParser()
    parser.add_argument("operation", choices=("verify", "snapshot", "compare", "seal", "consume-run", "generate", "seal-output", "verify-output", "publish-resource", "wait-ready", "verify-acceptance", "postflight-owned", "stop-owned", "interrupt-owned", "bootstrap-owned", "ack-owned", "verify-owner-stage"))
    parser.add_argument("--frame", required=True, type=Path)
    parser.add_argument("--repo", required=True, type=Path)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--output-seal", type=Path)
    parser.add_argument("--timeout-pid", type=int)
    parser.add_argument("--log", type=Path)
    args = parser.parse_args(arguments)
    if args.operation in ("bootstrap-owned", "stop-owned", "interrupt-owned", "ack-owned", "postflight-owned"):
        # 停止権限はsource/resource/fixed(frame)から独立した起動記録に限定する。
        with owned_dispatch_budget():
            spec = importlib.util.spec_from_file_location("owned_control", Path(__file__).with_name("owned_control.py"))
            owned = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(owned)
            output = owned.safe_output(args.frame.parent)
            if args.operation == "bootstrap-owned":
                owned.bootstrap(output, args.timeout_pid)
                return
            if args.operation == "ack-owned":
                raise SystemExit(owned.acknowledge(output))
            if args.operation == "postflight-owned":
                raise SystemExit(owned.postflight(output))
            raise SystemExit(owned.stop(output, args.operation == "interrupt-owned"))
    if args.operation in ("consume-run", "publish-resource"):
        watcher_budget()
    if args.operation == "consume-run":
        require_niceness(os.getpriority(os.PRIO_PROCESS, 0))
        generation_contract(args.repo).bound_controller_root(args.repo, args.frame)
        verify(args.frame, args.repo)
        consume_attempt(args.frame, args.repo)
    elif args.operation == "wait-ready":
        fixed_acceptance(args.frame, args.repo)
        from scripts.testing.git_object_sdk import msrv_adapter
        msrv_adapter.wait_ready(args.frame)
    elif args.operation == "verify-acceptance":
        fixed_acceptance(args.frame, args.repo).verify_final(args.frame)
    elif args.operation == "verify-owner-stage":
        if args.log is None:
            parser.error("verify-owner-stage requires --log")
        verify_owner_stage(args.frame, args.repo, args.log)
    elif args.operation == "publish-resource":
        publish_resource(args.frame, args.repo)
    elif args.operation == "verify":
        verify(args.frame, args.repo)
    elif args.operation == "seal":
        seal_frame(args.frame, args.repo)
    elif args.operation == "generate":
        generate_metadata(args.frame, args.repo)
    elif args.operation == "seal-output":
        if args.output_seal is None:
            parser.error("seal-output requires --output-seal")
        seal_output(args.frame, args.repo, args.output_seal)
    elif args.operation == "verify-output":
        if args.output_seal is None:
            parser.error("verify-output requires --output-seal")
        verify_output(args.frame, args.repo, args.output_seal)
    elif args.operation == "snapshot":
        if args.output is None:
            parser.error("snapshot requires --output")
        value = verify(args.frame, args.repo)
        with args.output.open("x", encoding="utf-8") as stream:
            stream.write(json.dumps(value, sort_keys=True, indent=2) + "\n")
    else:
        if args.baseline is None:
            parser.error("compare requires --baseline")
        expected = json.loads(args.baseline.read_text(encoding="utf-8"))
        require_same_snapshot(expected, verify(args.frame, args.repo))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError, json.JSONDecodeError, subprocess.SubprocessError) as error:
        print(f"fresh frame {type(error).__name__}: {error}", file=sys.stderr)
        raise SystemExit(1)
