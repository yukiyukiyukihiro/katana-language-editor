"""Fixed additive entry; raw audit and metadata seals are never rewritten."""

import argparse
import importlib.util
import os
from pathlib import Path
import subprocess
import sys
import time

from . import audit as A, contract as K, evidence as E, generation as G
from . import msrv_files as F

ROOT = Path(__file__).resolve().parents[3]
FUTURE = "tmp/acceptance/sdk-dual-graph-fresh-controller-20261023-attempt-02"
PYTHON = "/Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3"


def fixed(frame):
    if G.FRESH_CONTROLLER_RELATIVE != FUTURE:
        raise ValueError("future attempt mapping not adopted")
    output = G.bound_controller_root(ROOT, frame)
    F.safe(frame, directory=True)
    return output


def guard_module(frame):
    paths = [frame / "controller/frame_guard.py", frame.parent / "controller/frame_guard.py"]
    checksum = F.load(frame / "freeze.json")["controller_files"]["controller/frame_guard.py"]
    if any(F.sha(p) != checksum for p in paths):
        raise ValueError("fixed guard copy/hash mismatch")
    spec = importlib.util.spec_from_file_location("_fixed_sdk_frame_guard", paths[0])
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def check_preflight(frame):
    output = fixed(frame)
    guard = guard_module(frame)
    guard.require_niceness(os.getpriority(os.PRIO_PROCESS, 0))
    guard.require_same_snapshot(F.load(output / "fresh-start.json"), guard.verify(frame, ROOT))
    guard.verify_output(frame, ROOT, output / "generated-output-seal.json")
    local = F.root_sources(ROOT, output)
    lease = F.load(output / "edit-freeze-lease.json")
    generation = F.load(frame / "generation.json")
    if (lease != {"schema": "kle-sdk-active-edit-freeze-v1", "state": "active",
                  "frame_id": generation["frame_id"],
                  "actual_source_writes_forbidden": True}):
        raise ValueError("active parent source edit-freeze lease missing")
    return guard, local


def bootstrap_identity(frame):
    generation = F.load(frame / "generation.json")
    return {"frame_id": generation["frame_id"], "run_id": generation["run_id"],
            "controller_sha256": F.canonical(F.load(frame / "freeze.json")["controller_files"])}


def resource_identity(receipt):
    return {key: receipt[key] for key in
            ("watcher_pid", "timeout_pid", "owned_pgid", "process_identities", "deadline_ns")}


def bootstrap_record(frame, path, *, sealed_files=None):
    if sealed_files is not None:
        return F.receipt_json({"path": str(path), "sha256": sealed_files[str(path)]})
    seal = frame / "msrv-source-seal.json"
    if seal.exists():
        checksum = F.load(seal)["files"][str(path)]
        return F.receipt_json({"path": str(path), "sha256": checksum})
    return F.load(path)


def ready_identity(frame, *, sealed_files=None):
    saved = bootstrap_record(frame, frame.parent / "startup-ready-receipt.json",
                             sealed_files=sealed_files)["resource_receipt"]
    if saved != F.load(frame.parent / "resource-receipts/ready.json"):
        raise ValueError("atomic ready differs from original startup receipt")
    return resource_identity(F.receipt_json(saved))


def resume_resource(adapter, frame):
    files = F.load(frame / "msrv-source-seal.json")["files"]
    if not isinstance(files, dict):
        raise ValueError("bootstrap source seal files missing")
    observed = bootstrap_record(frame, frame / "bootstrap-checkpoints/1.json",
                                sealed_files=files)["observed"]
    adapter.identity = resource_identity(F.receipt_json(observed["resource_receipt"]))
    if adapter.identity != ready_identity(frame, sealed_files=files):
        raise ValueError("bootstrap resource identity changed")
    process = F.receipt_json(observed["process_snapshot"])
    adapter.last_mono = process["finished_monotonic_ns"]
    adapter.last_wall = process["finished_ns"]


def bootstrap_deadline(frame, *, require_seal=False):
    from .msrv_adapter import original_deadline
    seal = frame / "msrv-source-seal.json"
    if require_seal or seal.exists():
        files = F.load(seal)["files"]
        if not isinstance(files, dict):
            raise ValueError("bootstrap source seal files missing")
    else:
        files = None
    startup = bootstrap_record(frame, frame.parent / "startup-ready-receipt.json", sealed_files=files)
    receipt = F.receipt_json(startup["resource_receipt"])
    identity = resource_identity(receipt)
    deadline = original_deadline(receipt, frame.parent)
    for index, phase in ((0, "before-collect"), (1, "after-collect")):
        record = bootstrap_record(frame, frame / "bootstrap-checkpoints" / (str(index) + ".json"), sealed_files=files)
        if record["phase"] != phase or record["source_state"] != "incomplete-preflight":
            raise ValueError("bootstrap exact phase/order differs")
        resource = F.receipt_json(record["observed"]["resource_receipt"])
        if (resource_identity(resource) != identity
                or original_deadline(resource, frame.parent) != deadline
                or resource["deadline"] != receipt["deadline"]
                or record["observed"]["deadline_ns"] != deadline):
            raise ValueError("bootstrap original deadline differs")
    return deadline


def bootstrap_files(frame):
    directory = frame / "bootstrap-checkpoints"
    records = [directory / (str(i) + ".json") for i in range(2)]
    required = F.inventory(records)
    for path, phase in zip(records, ("before-collect", "after-collect")):
        record = F.load(path)
        if set(record) != {"phase", "source_state", "observed"} or record["phase"] != phase:
            raise ValueError("bootstrap exact phase/order differs")
        if record["source_state"] != "incomplete-preflight":
            raise ValueError("bootstrap must not claim complete source/plan/raw")
        F.merge(required, F.closure(record, within=frame.parent))
    startup = frame.parent / "startup-ready-receipt.json"
    F.merge(required, F.inventory([startup]))
    F.merge(required, F.closure(F.load(startup), within=frame.parent))
    return required


def _complete_git_sources(frame, deadline=None, *, _alias=False):
    from . import msrv_git_verify as Verify
    verifier = Verify.revalidate_alias_and_source_map if _alias else Verify.revalidate_and_source_map
    result = verifier(frame, F.load(frame / "metadata.json"), E.lock_packages(frame / "after.toml"))
    original = bootstrap_deadline(frame, require_seal=deadline is None)
    path = str(frame / "git-collector-receipt.json")
    receipt = F.receipt_json({"path": path, "sha256": result[path]})
    if (receipt["deadline_ns"] != original
            or (deadline is not None and deadline != original)):
        raise ValueError("collector deadline differs from authenticated watcher deadline")
    return result


def complete_git_sources(frame, deadline=None):
    return _complete_git_sources(frame, deadline)


def complete_alias_git_sources(frame, deadline=None):
    return _complete_git_sources(frame, deadline, _alias=True)


def check_frame(frame, *, _legacy=False):
    guard, local = check_preflight(frame)
    if _legacy:
        F.merge(local, complete_git_sources(frame))
    else:
        F.merge(local, complete_alias_git_sources(frame))
    F.merge(local, bootstrap_files(frame))
    return guard, local


def bootstrap_collect(frame, *, _alias=False):
    from . import msrv_adapter as Adapter, msrv_git_collect as Collect
    guard, local = check_preflight(frame)
    identity = bootstrap_identity(frame)
    before = {**input_map(frame, K.load_contract()), **local}
    resource = Adapter.FixedAdapter(frame, identity, checkpoint_directory="bootstrap-checkpoints")
    # 初回 collect は source seal 作成前の別段階である。
    resource.identity = ready_identity(frame, sealed_files=None)
    first = resource.resource_checkpoint("before-collect", frame, identity)
    F.dump(resource.directory / "0.json", {"phase": "before-collect",
           "source_state": "incomplete-preflight", "observed": first})
    deadline = first["deadline_ns"]
    collector = Collect.collect_alias_and_source_map if _alias else Collect.collect_and_source_map
    collected = collector(frame, F.load(frame / "metadata.json"),
                          E.lock_packages(frame / "after.toml"), deadline)
    _, after_local = check_preflight(frame)
    if (bootstrap_identity(frame) != identity
            or {**input_map(frame, K.load_contract()), **after_local} != before
            or F.inventory(before) != before):
        raise ValueError("preflight inputs/source changed during collection")
    second = resource.resource_checkpoint("after-collect", frame, identity)
    F.dump(resource.directory / "1.json", {"phase": "after-collect",
           "source_state": "incomplete-preflight", "observed": second})
    verifier = complete_alias_git_sources if _alias else complete_git_sources
    verified = verifier(frame, deadline)
    if time.monotonic_ns() >= deadline:
        raise ValueError("original watcher deadline expired before source seal")
    if collected != verified:
        raise ValueError("collector/full pure reverify map differs")
    F.merge(after_local, verified)
    F.merge(after_local, bootstrap_files(frame))
    return guard, after_local


def input_map(frame, data):
    sources = A.required_sources(ROOT, data)
    paths = [frame / name for name in A.INPUTS]
    paths.extend(ROOT / name for name in sources)
    paths.extend(frame / "controller" / name for name in A.CONTROLLERS)
    return F.inventory(paths)


def binding(frame, local):
    generation = F.load(frame / "generation.json")
    freeze = F.load(frame / "freeze.json")
    if F.load(frame / "msrv-source-seal.json") != source_seal_value(frame, local):
        raise ValueError("additive complete source seal changed")
    return {"frame_id": generation["frame_id"], "run_id": generation["run_id"],
            "freeze_sha256": F.sha(frame / "freeze.json"),
            "generation_sha256": F.sha(frame / "generation.json"),
            "selection_sha256": F.sha(frame / "sdk-pin-selection.json"),
            "contract_sha256": K.EXPECTED_SHA256,
            "source_seal_sha256": F.sha(frame / "msrv-source-seal.json"),
            "lock_sha256": F.sha(ROOT / "Cargo.lock"),
            "controller_sha256": F.canonical(freeze["controller_files"]),
            "output_seal_sha256": F.sha(frame.parent / "generated-output-seal.json")}


def source_seal_value(frame, local):
    return {"schema": "kle-sdk-msrv-additive-source-seal-v1",
            "root_source_paths": F.descriptor(frame.parent / "source-paths.sorted.nul"),
            "root_source_hashes": F.descriptor(frame.parent / "source.sha256"),
            "metadata_output_seal": F.descriptor(frame.parent / "generated-output-seal.json"),
            "files": local}


def derive_plan(frame, bound):
    from . import msrv_plan as P
    data = K.load_contract()
    return P.build(F.load(frame / "metadata-full.json"), F.load(frame / "metadata.json"),
                   E.lock_packages(frame / "after.toml"), data,
                   F.load(frame / "sdk-pin-selection.json")["target"],
                   F.read(frame / "target-cfg.txt").decode("utf-8"), bound)


def raw_argv(frame):
    return [PYTHON, "-B", "-m", "scripts.testing.git_object_sdk.audit",
            "--frame", str(frame), "--report", "audit.json"]


def run_raw(frame, bound):
    directory = frame / "raw-audit"
    directory.mkdir(mode=0o700)
    # 同一 timeout group 内で起動し、OS の実終了値をそのまま保持する。
    env = dict(os.environ)
    env.pop("PYTHONPATH", None)
    started = time.monotonic_ns()
    failure = None
    pid = pgid = exit_code = None
    with (directory / "stdout.raw").open("xb") as stdout, (directory / "stderr.raw").open("xb") as stderr:
        try:
            with subprocess.Popen(raw_argv(frame), cwd=ROOT, env=env,
                                  stdin=subprocess.DEVNULL, stdout=stdout, stderr=stderr,
                                  start_new_session=False) as process:
                pid = process.pid
                try:
                    pgid = os.getpgid(pid)
                    if pgid != os.getpgrp():
                        raise ValueError("raw audit escaped original timeout group")
                    exit_code = process.wait()
                except BaseException as error:
                    failure = error
                    if process.poll() is None:
                        process.kill()
                    exit_code = process.wait()
        except OSError as error:
            failure = error
    receipt = {"binding": bound, "argv": raw_argv(frame), "completed": failure is None,
               "pid": pid, "pgid": pgid, "cwd": str(ROOT), "exit_code": exit_code,
               "reap_scope": "direct-child" if pid is not None else "not-spawned",
               "failure_type": type(failure).__name__ if failure is not None else None,
               "started_monotonic_ns": started,
               "finished_monotonic_ns": time.monotonic_ns(),
               "stdout": F.descriptor(directory / "stdout.raw"),
               "stderr": F.descriptor(directory / "stderr.raw"),
               "report": F.descriptor(frame / "audit.json") if (frame / "audit.json").is_file() else None}
    F.dump(directory / "receipt.json", receipt)
    if failure is not None:
        raise failure
    return receipt


def classify(raw, plan, bound, expected_inputs, argv):
    if (raw.get("argv") != argv or raw.get("binding") != bound
            or raw.get("completed") is not True or type(raw.get("exit_code")) is not int):
        raise ValueError("not fixed completed raw CLI receipt")
    for name in ("stdout", "stderr", "report"):
        F.receipt(raw[name])
    report = F.load(raw["report"]["path"])
    if (report.get("schema") != "kle-sdk-audit-result-v1" or report.get("errors") != []
            or report.get("input_sha256") != expected_inputs
            or F.inventory(expected_inputs) != expected_inputs
            or report.get("target") != plan["target"]
            or report.get("contract_id") != plan["contract_id"]):
        raise ValueError("raw incomplete/error/source set/target mismatch")
    unknown = report.get("unknown_msrv")
    if (raw["exit_code"] == 0 and report.get("status") == "pass"
            and report.get("ok") is True and unknown == [] and plan["unknown_msrv"] == []):
        return "accepted"
    if (raw["exit_code"] == 1 and report.get("status") == "pending"
            and report.get("ok") is False and isinstance(unknown, list) and unknown
            and unknown == plan["unknown_msrv"]):
        return "awaiting_msrv"
    raise ValueError("raw exit/status/metadata unknown set mismatch")


def complete_freeze(frame, bound):
    guard, local = check_frame(frame)
    if binding(frame, local) != bound:
        raise ValueError("source/frame binding changed")
    values = dict(local)
    values.update(input_map(frame, K.load_contract()))
    paths = [frame / name for name in ("msrv-plan.json", "audit.json", "generation-attempt-consumed.json",
                                      "metadata-generation-started.json", "msrv-source-seal.json")]
    paths.extend(frame.parent / name for name in ("source-paths.sorted.nul", "source.sha256",
                 "generated-output-seal.json", "fresh-start.json", "edit-freeze-lease.json"))
    paths.extend((frame / "raw-audit").iterdir())
    values.update(F.inventory(paths))
    values.update({str(path): F.sha(path) for path in guard.expected_paths(frame, ROOT).values()})
    return values


def final_files(frame):
    required = complete_freeze(frame, F.load(frame / "msrv-plan.json")["binding"])
    if F.load(frame / "raw-metadata-seal.json") != {
            "schema": "kle-sdk-raw-metadata-seal-v1", "files": required}:
        raise ValueError("raw/metadata seal changed before final acceptance")
    paths = [frame.parent / "generated-output-seal.json", frame / "audit.json",
             frame / "msrv-plan.json", frame / "acceptance.json", frame / "raw-audit/receipt.json",
             frame / "raw-metadata-seal.json", frame.parent / "startup-ready-receipt.json"]
    for path in paths:
        F.merge(required, F.inventory([path]))
        F.merge(required, F.closure(F.load(path)))
    if (frame / "msrv-capture.json").exists():
        capture = F.load(frame / "msrv-capture.json")
        F.merge(required, F.inventory([frame / "msrv-capture.json"]))
        F.merge(required, F.closure(capture))
        for field in ("files_before", "files_after"):
            F.merge(required, capture[field])
        producer_manifest(frame)
        # producer 自己申告だけでなく、親 adapter の保存全 checkpoint を独立収集する。
    checkpoint_dir = frame / "adapter-checkpoints"
    if checkpoint_dir.exists():
        for path in F.tree_files(checkpoint_dir):
            F.merge(required, F.inventory([path]))
            if path.suffix == ".json":
                F.merge(required, F.closure(F.load(path), within=frame.parent))
    capture_dir = frame / "msrv-capture"
    if capture_dir.exists():
        for path in F.tree_files(capture_dir):
            F.merge(required, F.inventory([path]))
            if path.suffix == ".json":
                F.merge(required, F.closure(F.load(path)))
    return required


def producer_manifest(frame):
    manifest = F.load(frame / "msrv-capture/producer-manifest.json")
    own = []
    for path in sorted((frame / "adapter-checkpoints").glob("*.json"),
                       key=lambda p: int(p.stem) if p.stem.isdecimal() else -1):
        record = F.load(path)
        if path.stem.isdecimal() and record["phase"] != "nonce-issuance":
            own.append(record)
    if not own or manifest.get("guard_observations") != own:
        raise ValueError("producer ordered checkpoint receipt set incomplete")
    consumed = F.load(frame / "adapter-checkpoints/nonce-consumed.json")
    if manifest.get("nonce_receipt") != consumed:
        raise ValueError("producer nonce receipt missing/changed")
    required = F.closure(own, within=frame.parent)
    F.merge(required, F.closure(consumed, within=frame.parent))
    if (not manifest.get("seal_required") is True or
            any(manifest.get("files", {}).get(p) != h or
                manifest.get("guard_receipt_files", {}).get(p) != h for p, h in required.items())):
        raise ValueError("producer final manifest omitted resource/raw/nonce evidence")
    return required


def verify_final(frame):
    check_frame(frame)
    F.verify_seal(frame.parent / "acceptance-output-seal.json", final_files(frame))


def run(frame):
    if (frame / "audit.json").exists() or (frame / "audit.json").is_symlink():
        raise ValueError("raw audit already consumed")
    guard, local = bootstrap_collect(frame, _alias=True)
    if F.inventory(local) != local:
        raise ValueError("complete source changed before seal")
    F.dump(frame / "msrv-source-seal.json", source_seal_value(frame, local))
    bound = binding(frame, local)
    if check_frame(frame)[1] != local:
        raise ValueError("complete source changed before raw audit")
    expected = input_map(frame, K.load_contract())
    raw = run_raw(frame, bound)
    plan = derive_plan(frame, bound)
    F.dump(frame / "msrv-plan.json", plan)
    state = classify(raw, plan, bound, expected, raw_argv(frame))
    F.seal(frame / "raw-metadata-seal.json", complete_freeze(frame, bound),
           schema="kle-sdk-raw-metadata-seal-v1")
    capture = None
    producer_error = None
    if state == "awaiting_msrv":
        from . import msrv_adapter as Adapter
        adapter = Adapter.FixedAdapter(frame, bound)
        resume_resource(adapter, frame)
        try:
            from . import msrv_capture as Producer
            # 旧 schema の自称 policy を受け入れる互換 fallback は作らない。
            if Producer.GUARD_POLICY != adapter.policy():
                raise ValueError("producer/adapter policy I/F repair not integrated")
            capture = Producer.capture(frame, adapter)
            F.dump(frame / "msrv-capture.json", capture)
        except (OSError, ValueError, KeyError, TypeError, ImportError, subprocess.SubprocessError) as error:
            producer_error = type(error).__name__ + ": " + str(error)
    from . import msrv_state as V
    result = V.verify(raw, plan, capture, bound, frame=frame)
    if producer_error:
        result["errors"].append(producer_error)
    if binding(frame, check_frame(frame)[1]) != bound or derive_plan(frame, bound) != plan:
        raise ValueError("source or independently derived plan changed")
    classify(raw, plan, bound, expected, raw_argv(frame))
    F.dump(frame / "acceptance.json", result)
    F.seal(frame.parent / "acceptance-output-seal.json", final_files(frame))
    verify_final(frame)
    return result["exit_code"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--frame", required=True, type=Path)
    args = parser.parse_args()
    try:
        return run(args.frame)
    except (OSError, ValueError, KeyError, TypeError, ImportError, UnicodeError,
            subprocess.SubprocessError) as error:
        print(f"fixed acceptance failed: {type(error).__name__}: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
