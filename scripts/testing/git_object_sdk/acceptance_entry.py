"""Fixed SDK acceptance admission and authenticated bootstrap handling."""

import importlib.util

from . import generation as G
from . import msrv_files as F
from .acceptance_context import FUTURE, ROOT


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
