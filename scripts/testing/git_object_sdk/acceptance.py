"""Fixed additive entry; raw audit and metadata seals are never rewritten."""

import argparse
import os
from pathlib import Path
import subprocess
import sys
import time

from . import acceptance_stage as stage
from . import audit as A, contract as K, evidence as E, generation as G, msrv_files as F
from .acceptance_context import FUTURE, PYTHON, ROOT
from .acceptance_entry import (bootstrap_deadline, bootstrap_files, bootstrap_identity,
                               bootstrap_record, fixed, guard_module, ready_identity,
                               resource_identity, resume_resource)
from .acceptance_sources import (_complete_git_sources, complete_alias_git_sources,
                                 complete_git_sources, input_map)
from .acceptance_stage import binding, classify, derive_plan, producer_manifest, source_seal_value


def raw_argv(frame):
    return stage.raw_argv(frame, PYTHON)


def run_raw(frame, bound):
    return stage.capture_raw(frame, bound, raw_argv(frame))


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
