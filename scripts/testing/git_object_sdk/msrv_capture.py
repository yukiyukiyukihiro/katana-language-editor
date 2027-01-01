"""Fixed producer, callable only by the trusted in-process outer guard adapter.

No CLI and no command/compiler/contract/skip injection surface. This module
collects evidence, never derives compile coverage or accepts an audit result.
"""

import os
from pathlib import Path

from . import msrv_capture_context as C
from . import msrv_capture_io as IO
from .msrv_capture_observations import artifact_observations as _artifact_observations
from .msrv_capture_observations import observe as _observe
from .msrv_capture_observations import toolchain as _toolchain
from .msrv_capture_session import GuardSession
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


class _GuardSession(GuardSession):
    def __init__(self, adapter, frame, binding):
        super().__init__(adapter, frame, binding, GUARD_POLICY)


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
