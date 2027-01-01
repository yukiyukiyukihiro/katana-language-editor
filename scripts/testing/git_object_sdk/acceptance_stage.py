"""Fixed SDK acceptance stage execution, classification, and sealing."""

import os
import subprocess
import time

from . import contract as K, evidence as E
from . import msrv_files as F
from .acceptance_context import ROOT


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


def raw_argv(frame, interpreter):
    return [interpreter, "-B", "-m", "scripts.testing.git_object_sdk.audit",
            "--frame", str(frame), "--report", "audit.json"]


def capture_raw(frame, bound, argv):
    directory = frame / "raw-audit"
    directory.mkdir(mode=0o700)
    env = dict(os.environ)
    env.pop("PYTHONPATH", None)
    started = time.monotonic_ns()
    failure = None
    pid = pgid = exit_code = None
    with (directory / "stdout.raw").open("xb") as stdout, (directory / "stderr.raw").open("xb") as stderr:
        try:
            with subprocess.Popen(argv, cwd=ROOT, env=env,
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
    receipt = {"binding": bound, "argv": argv, "completed": failure is None,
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
