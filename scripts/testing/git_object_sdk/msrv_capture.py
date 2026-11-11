"""Fixed producer, callable only by the trusted in-process outer guard adapter.

No CLI and no command/compiler/contract/skip injection surface. This module
collects evidence, never derives compile coverage or accepts an audit result.
"""

import os
import copy
from pathlib import Path
import time

from . import msrv_capture_context as C
from . import msrv_capture_io as IO
from . import generation as G
from . import contract as K

GUARD_POLICY = {"owned_root": str(C.OWNED_ROOT), "timeout_seconds": 600,
                "free_floor_bytes": 12 * 1024 ** 3, "growth_cap_bytes": 6 * 1024 ** 3,
                "du_df_sample_timeout_seconds": 1, "foreign_observation_timeout_seconds": 0.5,
                "ownership_verified": True, "measurement_active": True,
                "postflight_required": True, "frozen_source_complete": True,
                "raw_pending_verified": True, "plan_verified": True,
                "frame_consumed": True, "output_seal_verified": True}


class CapturePending(ValueError):
    """観測不足・未対応入力。入力/cacheを補修せず親へ返す。"""


class _GuardSession:
    def __init__(self, adapter, frame, binding):
        self.adapter, self.frame, self.binding = adapter, frame, binding
        self.identity = None
        self.process_files = {}
        self.process_observations = []
        self.guard_observations = []
        self.guard_files = {}
        self.last_wall_ns = None
        self.last_monotonic_ns = None
        self.last_ps_times = None
        self.nonce_receipt = None

    def retain_files(self, values):
        for path, digest in values.items():
            if path in self.guard_files and self.guard_files[path] != digest:
                raise ValueError("immutable guard receipt reused with different bytes")
            self.guard_files[path] = digest

    def retain_resource(self, observed):
        descriptor = observed["resource_receipt"]
        self.retain_files(IO.receipt_closure(descriptor, self.frame.parent))
        receipt = IO.loads(IO.safe_path(descriptor["path"]).read_bytes())
        for key in ("frame_id", "run_id", "deadline_ns", "sample_ns", "watcher_pid", "timeout_pid", "owned_pgid"):
            if type(receipt[key]) is not type(observed[key]) or receipt[key] != observed[key]:
                raise ValueError("resource receipt identity mismatch")
        for key in ("initial_sample", "latest_sample", "foreign_observation"):
            raw = receipt[key]
            if not isinstance(raw, dict) or set(raw) != {"path", "sha256"}:
                raise ValueError("missing resource sample descriptor")
            self.retain_files(IO.receipt_files(raw, self.frame.parent))
            sample = IO.loads(IO.safe_path(raw["path"]).read_bytes())
            retained = IO.receipt_files(sample, self.frame.parent)
            if not retained:
                raise ValueError("resource sample raw receipts missing")
            self.retain_files(retained)
        self.retain_files(IO.receipt_files(receipt, self.frame.parent))
        self.retain_files(IO.receipt_closure(observed, self.frame.parent))

    def child_nonce(self):
        issued = self.adapter.child_nonce(self.frame, dict(self.binding))
        if not isinstance(issued, dict) or set(issued) != {"nonce", "receipt"}:
            raise ValueError("nonce issuance receipt required")
        self.retain_files(IO.receipt_closure(issued["receipt"], self.frame.parent))
        receipt = IO.loads(IO.safe_path(issued["receipt"]["path"]).read_bytes())
        for key, expected in (("nonce", issued["nonce"]), ("frame_id", self.binding["frame_id"]),
                              ("run_id", self.binding["run_id"])):
            if receipt.get(key) != expected:
                raise ValueError("nonce receipt binding mismatch")
        self.retain_files(IO.receipt_files(receipt, self.frame.parent))
        self.nonce_receipt = issued
        return issued["nonce"]

    def seal_evidence(self):
        if not self.guard_observations or not self.process_observations or self.nonce_receipt is None:
            raise ValueError("checkpoint/process/nonce evidence missing before seal")
        required = {}
        for observation in self.guard_observations:
            required.update(IO.receipt_closure(observation["observed"], self.frame.parent))
        required.update(IO.receipt_closure(self.nonce_receipt["receipt"], self.frame.parent))
        if required != self.guard_files:
            raise ValueError("guard receipt closure missing from final manifest")
        files = {**self.guard_files, **self.process_files}
        if any(IO.sha(path) != digest for path, digest in files.items()):
            raise ValueError("retained receipt changed before final seal")
        return {"guard_observations": copy.deepcopy(self.guard_observations),
                "process_observations": copy.deepcopy(self.process_observations),
                "nonce_receipt": copy.deepcopy(self.nonce_receipt),
                "guard_receipt_files": dict(self.guard_files)}

    def topology(self, observed):
        descriptor = observed["process_snapshot"]
        path = IO.safe_path(descriptor["path"])
        if not path.is_relative_to(self.frame.parent) or IO.sha(path) != descriptor["sha256"]:
            raise ValueError("process snapshot is outside current frame output or changed")
        IO.descriptor(path, IO.JSON_CAP)
        receipt = IO.loads(path.read_bytes())
        if (receipt["argv"] != C.PROCESS_ARGV or type(receipt["exit_code"]) is not int or
                receipt["exit_code"] != 0 or receipt["completed"] is not True):
            raise ValueError("missing actual fixed process-facts capture")
        rows = C.parse_processes(IO.read_observation(receipt))
        now = time.time_ns()
        IO.process_freshness(receipt, now)
        times = (receipt["started_ns"], receipt["finished_ns"])
        if self.last_ps_times is not None and any(a < b for a, b in zip(times, self.last_ps_times)):
            raise ValueError("process capture clock reversed between checkpoints")
        self.last_ps_times = times
        if self.last_wall_ns is not None and now < self.last_wall_ns:
            raise ValueError("wall clock reversed between checkpoints")
        self.last_wall_ns = now
        topology = C.bind_topology(rows, observed, {"pid": os.getpid(), "ppid": os.getppid(),
                                                   "pgid": os.getpgrp(), "uid": os.getuid()})
        for pid, row in topology.items():
            os.kill(pid, 0)
            if os.getpgid(pid) != row["pgid"]:
                raise ValueError("live kernel process group differs from snapshot")
        for raw in (descriptor, receipt["stdout"], receipt["stderr"]):
            raw_path = IO.safe_path(raw["path"])
            if not raw_path.is_relative_to(self.frame.parent) or IO.sha(raw_path) != raw["sha256"]:
                raise ValueError("process facts raw receipt changed")
            self.process_files[str(raw_path)] = raw["sha256"]
        stable = {str(pid): row for pid, row in topology.items()}
        self.process_observations.append({"snapshot": descriptor, "topology": stable})
        return stable

    def checkpoint(self, phase):
        observed = self.adapter.checkpoint(phase, self.frame, dict(self.binding))
        for key, value in GUARD_POLICY.items():
            if key not in observed or type(observed[key]) is not type(value) or observed[key] != value:
                raise ValueError("outer guard policy differs: " + key)
        if (observed.get("frame_id") != self.binding["frame_id"] or
                observed.get("run_id") != self.binding["run_id"]):
            raise ValueError("outer guard ownership/run mismatch")
        topology = self.topology(observed)
        if os.getpriority(os.PRIO_PROCESS, 0) < 19:
            raise ValueError("producer must inherit nice19")
        now = time.monotonic_ns()
        if self.last_monotonic_ns is not None and now < self.last_monotonic_ns:
            raise ValueError("monotonic clock reversed between checkpoints")
        self.last_monotonic_ns = now
        if (type(observed.get("sample_ns")) is not int or
                not 0 <= now - observed["sample_ns"] <= 2 * 10 ** 9 or
                type(observed.get("deadline_ns")) is not int or
                not now < observed["deadline_ns"] <= now + 600 * 10 ** 9):
            raise ValueError("outer guard measurement/deadline stale")
        identity = {key: observed[key] for key in (*GUARD_POLICY, "watcher_pid", "timeout_pid", "owned_pgid",
                                                  "frame_id", "run_id", "deadline_ns")}
        identity["topology"] = topology
        if self.identity is not None and identity != self.identity:
            raise ValueError("outer guard identity changed")
        self.identity = identity
        self.retain_resource(observed)
        self.guard_observations.append({"phase": phase, "observed": copy.deepcopy(observed)})
        return observed

    def freeze(self):
        values = self.adapter.freeze(self.frame, dict(self.binding))
        required = {str(C.REPO / "Cargo.lock"), str(self.frame / "msrv-plan.json")}
        required.update(str(self.frame / name) for name in (
            "metadata-full.json", "metadata.json", "target-cfg.txt", "cargo-context.json",
            "before.toml", "after.toml", "baseline.json", "generation.json", "freeze.json",
            "sdk-pin-selection.json", "audit.json"))
        required.add(str(K.DATA_DIR / (K.ACTIVE + ".json")))
        required.update(str(C.REPO / "scripts/testing/git_object_sdk" / name)
                        for name in ("msrv_capture.py", "msrv_capture_context.py", "msrv_capture_io.py"))
        if not isinstance(values, dict) or not required.issubset(values):
            raise ValueError("outer guard source/frame/lock/contract/plan freeze incomplete")
        for path, digest in values.items():
            if IO.sha(path) != digest:
                raise ValueError("outer guard freeze observation differs")
        if values[str(C.REPO / "Cargo.lock")] != self.binding["lock_sha256"]:
            raise ValueError("actual lock differs from binding")
        bound_files = {"freeze.json": "freeze_sha256", "generation.json": "generation_sha256",
                       "sdk-pin-selection.json": "selection_sha256"}
        if any(values[str(self.frame / name)] != self.binding[key] for name, key in bound_files.items()):
            raise ValueError("frame files differ from binding")
        if self.binding["contract_sha256"] != K.EXPECTED_SHA256:
            raise ValueError("contract differs from fixed active contract")
        return dict(values)


def _observe(session, destination, name, argv, env):
    session.checkpoint("before-" + name)
    output = destination / name
    output.mkdir(mode=0o700)
    return IO._capture_process(argv, env, C.REPO, output, session.checkpoint)


def _toolchain(session, destination, env):
    receipts, tools = {}, {}
    rustup_before = IO.sha(C.RUSTUP)
    for program in ("cargo", "rustc"):
        locate = _observe(session, destination, program + "-locate",
                          [str(C.RUSTUP), "which", "--toolchain", C.VERSION, program], env)
        binary = C.located_binary(IO.read_observation(locate), program)
        digest = IO.sha(binary)
        verbose = _observe(session, destination, program + "-version", [str(binary), "-vV"], env)
        text = IO.read_observation(verbose)
        C.parse_version(text, program)
        if IO.sha(binary) != digest:
            raise ValueError("toolchain binary changed during version observation")
        tools[program] = {"path": str(binary), "sha256": digest, "version_verbose": text}
        receipts[program + "_locate"], receipts[program + "_version"] = locate, verbose
    for name, extra in (("host_cfg", []), ("target_cfg", ["--target", C.HOST])):
        receipt = _observe(session, destination, name,
                           [tools["rustc"]["path"], "--print", "cfg", *extra], env)
        tools[name], receipts[name] = IO.read_observation(receipt), receipt
    if tools["host_cfg"] != tools["target_cfg"] or not tools["host_cfg"]:
        raise ValueError("native host/target cfg observations disagree")
    G.cfg_facts(tools["host_cfg"])
    if IO.sha(C.RUSTUP) != rustup_before:
        raise ValueError("toolchain locator changed")
    return tools, receipts, {str(C.RUSTUP): rustup_before}


def _artifact_observations(stdout, child):
    files, sources = {}, set()
    with IO.safe_path(stdout).open("rb") as stream:
        count = 0
        while line := stream.readline(IO.JSON_CAP + 1):
            count += 1
            if count > IO.FILE_COUNT_CAP:
                raise ValueError("Cargo message count cap exceeded")
            message = IO.loads(line)
            if not isinstance(message, dict):
                raise ValueError("Cargo message is not an object")
            if message.get("reason") != "compiler-artifact":
                continue
            sources.add(str(IO.safe_path(message["target"]["src_path"])))
            outputs = list(message["filenames"])
            if message.get("executable") is not None:
                outputs.append(message["executable"])
            for value in outputs:
                path = IO.safe_path(value)
                if not path.is_relative_to(child):
                    raise ValueError("artifact output escapes empty child")
                files[str(path)] = IO.sha(path)
    return files, sources


def _capture(frame, guard):
    frame = IO.safe_path(frame, directory=True)
    if not frame.is_relative_to(C.REPO / "tmp/acceptance"):
        raise ValueError("frame outside acceptance scratch")
    plan_path = IO.safe_path(frame / "msrv-plan.json")
    plan_digest = IO.descriptor(plan_path)["sha256"]
    plan = IO.loads(plan_path.read_bytes())
    binding = plan["binding"]
    C.require_binding(binding)
    consumer = plan["consumer"]
    local_inputs = C.consumer_paths(consumer, binding)
    if (plan.get("schema") != "kle-sdk-msrv-plan-v1" or plan.get("host") != C.HOST or
            plan.get("target") != C.HOST or not isinstance(plan.get("units"), list) or not plan["units"]):
        raise ValueError("fixed native plan required")
    if len({unit["package_id"] for unit in plan["units"]}) != 75:
        raise ValueError("fixed plan must cover all 75 package identities")
    session = _GuardSession(guard, frame, binding)
    session.checkpoint("producer-entry")
    data = K.load_contract()
    if plan.get("contract_id") != data["id"]:
        raise ValueError("plan contract differs from fixed active contract")
    C.reject_configs()
    C.child_environment(os.environ, str(C.OWNED_ROOT))
    frozen = session.freeze()
    for path in local_inputs:
        if frozen.get(str(path)) != IO.sha(path):
            raise ValueError("local consumer inputs absent from complete parent source freeze")
    for relative, digest in data["manifest17_after"].items():
        if frozen.get(str(C.REPO / relative)) != digest:
            raise ValueError("fixed source17 missing or changed")
    if frozen[str(plan_path)] != plan_digest:
        raise ValueError("plan changed during producer entry")
    # nonceはcontroller発行値。run_idそのものをpathへ無加工で展開しない。
    nonce = session.child_nonce()
    child = C.create_child(nonce)
    env, unknown = C.child_environment(os.environ, child["path"])
    destination = frame / "msrv-capture"
    destination.mkdir(mode=0o700)
    IO.exclusive_json(destination / "preflight.json", {"binding": binding, "child": child,
                      "guard": session.identity, "unknown_environment": unknown})
    tools, observations, locator = _toolchain(session, destination, env)
    IO.exclusive_json(destination / "observation-manifest.json", {
        "schema": "kle-sdk-msrv-producer-observations-v1", "binding": binding,
        "plan_sha256": IO.canonical_sha(plan), "observations": observations,
        "files": IO.tree_files(destination), "locator": locator})
    sources, ancillary_sources, source_files, checksums_before = C.plan_source_observations(plan, frozen, frame=frame)
    if len(sources) != 75:
        raise ValueError("source observations must cover all 75 package identities")
    IO.exclusive_json(destination / "source-preflight.json", {
        "cwd": str(C.REPO), "sources": sources, "ancillary_sources": ancillary_sources,
        "checksum_observations_before": checksums_before,
        "plan_sha256": IO.canonical_sha(plan)})
    before = {**frozen, **source_files, **locator}
    before.update({tool["path"]: tool["sha256"] for tool in (tools["cargo"], tools["rustc"])})
    IO.exclusive_json(destination / "inputs-before.json", before)
    if session.freeze() != frozen or any(IO.sha(path) != digest for path, digest in before.items()):
        raise ValueError("source/frame changed before single check")
    if any(Path(child["path"]).iterdir()):
        raise ValueError("child no longer empty before check")
    C.reject_configs()
    check = _observe(session, destination, "check", C.check_argv(tools["cargo"]["path"]), env)
    session.checkpoint("post-check")
    after = {path: IO.sha(path) for path in before}
    outputs = IO.tree_files(Path(child["path"]))
    errors = []
    try:
        artifact_files, artifact_sources = _artifact_observations(check["stdout"]["path"], Path(child["path"]))
        outputs.update(artifact_files)
        if not artifact_sources.issubset(before):
            errors.append("artifact source missing from pre-check source freeze")
        after.update({path: IO.sha(path) for path in artifact_sources})
    except (OSError, ValueError, KeyError, TypeError) as exc:
        errors.append(type(exc).__name__ + ": " + str(exc))
    after.update(outputs)
    sources_after, ancillary_after, source_files_after, checksums_after = C.plan_source_observations(plan, frozen, frame=frame)
    if (sources_after != sources or ancillary_after != ancillary_sources or
            source_files_after != source_files or checksums_after != checksums_before):
        errors.append("registry source inventory changed across check")
    if session.freeze() != frozen or any(after[path] != digest for path, digest in before.items()):
        errors.append("source/frame/lock/contract/plan changed across check")
    C.reject_configs()
    after.update(IO.tree_files(destination))
    after.update(session.process_files)
    result = {"schema": "kle-sdk-msrv-capture-v1", "binding": binding,
              "plan_sha256": IO.canonical_sha(plan), "argv": check["argv"],
              "exit_code": check["exit_code"], "completed": check["completed"] and not errors,
              "stdout": check["stdout"], "stderr": check["stderr"], "toolchain": tools,
              "child": child, "files_before": before, "files_after": after, "sources": sources,
              "process": check, "observations": observations, "guard": session.identity,
              "consumer": consumer, "cwd": str(C.REPO), "ancillary_sources": ancillary_sources,
              "checksum_observations": {path: {"before": value, "after": checksums_after.get(path)}
                                        for path, value in checksums_before.items()},
              "observation_errors": errors}
    session.checkpoint("producer-postflight")
    session.checkpoint("producer-seal-ready")
    result["files_after"].update(session.process_files)
    result["files_after"].update(session.guard_files)
    if any(IO.sha(path) != digest for path, digest in session.guard_files.items()):
        raise ValueError("guard receipts changed before seal")
    if (session.freeze() != frozen or any(IO.sha(path) != digest for path, digest in before.items()) or
            any(C.checksum_observation(Path(path).parent) != value
                for path, value in checksums_before.items())):
        raise ValueError("source/checksum/freeze changed before final seal")
    guard_evidence = session.seal_evidence()
    IO.exclusive_json(destination / "capture.json", result)
    IO.exclusive_json(destination / "producer-manifest.json", {
        "schema": "kle-sdk-msrv-producer-manifest-v1", "binding": binding,
        "plan_sha256": IO.canonical_sha(plan), "capture": IO.descriptor(destination / "capture.json"),
        "observation_manifest": IO.descriptor(destination / "observation-manifest.json"),
        "raw_stdout": check["stdout"], "raw_stderr": check["stderr"],
        "files": {**IO.tree_files(destination), **session.process_files, **session.guard_files},
        **guard_evidence, "seal_required": True})
    if errors:
        raise ValueError("capture saved but producer postflight failed")
    return result


def capture(frame, guard):
    """親のraw-pending/plan/seal確認後に呼ぶ唯一の固定実行入口。"""
    try:
        return _capture(frame, guard)
    except (OSError, ValueError, KeyError, TypeError) as exc:
        raise CapturePending("fixed capture pending; no input/cache repair: " + str(exc)) from exc
