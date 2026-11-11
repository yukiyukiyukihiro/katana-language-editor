#!/usr/bin/env python3
"""Run synthetic intake with Cargo-built binaries under the existing controller guard.

The controller must enforce its source freeze, nice 19, one job, 600-second
deadline and 12 GiB free-space floor. Trusted Cargo/toolchain and actual build
subprocesses are assumed; this diagnostic is not native or release evidence.
"""

import argparse
import json
import os
from pathlib import Path
import subprocess
import sys

from functional_frame_build import build, verify_snapshots

ORIGINAL = "日x本x\n⭐️ / ☆\n"
SECONDARY = "second document untouched\n"
STAGES = ("original", "selected", "preedit", "commit", "resize")


def validate_args(args):
    if not args.target_dir.is_absolute():
        raise ValueError("--target-dir must be absolute")
    output = args.output
    if not output.is_absolute():
        raise ValueError("--output must be absolute")
    if os.path.lexists(output):
        raise ValueError(f"--output must not exist: {output}")
    args.output = output.resolve()


def run_logged(binary, command, log_dir, label, required_exit, snapshots):
    verify_snapshots(snapshots)
    try:
        result = subprocess.run([str(binary), *command], cwd=log_dir, capture_output=True, check=False)
    finally:
        verify_snapshots(snapshots)
    (log_dir / f"{label}.raw.stdout").write_bytes(result.stdout)
    (log_dir / f"{label}.raw.stderr").write_bytes(result.stderr)
    (log_dir / f"{label}.exit.txt").write_text(f"{result.returncode}\n", encoding="ascii")
    if result.returncode != required_exit:
        raise RuntimeError(f"{label} exit was {result.returncode}; expected {required_exit}")
    return result


def expected_state(stage, workspace):
    edited = stage in ("commit", "resize")
    selected = stage != "original"
    return {
        "kind": "text", "path": str(workspace / "document.md"),
        "text": "入力" if edited else ORIGINAL,
        "selection_anchor": 6 if edited else (0 if selected else 22),
        "selection_focus": 6 if edited else 22,
        "document_revision": 2 if edited else 1, "read_only": False,
        "dirty": edited, "undo_len": 1 if edited else 0, "redo_len": 0,
        "active_index": 0,
        "search": {"visible": False, "query": "", "replacement": "", "regex": False,
                   "case_sensitive": False, "whole_word": False, "matches": [],
                   "active_index": None, "validation_error": None, "pending_scroll": None},
    }


def same_typed_value(actual, expected):
    if type(actual) is not type(expected):
        return False
    if isinstance(expected, dict):
        return (set(actual) == set(expected)
                and all(same_typed_value(actual[key], value) for key, value in expected.items()))
    if isinstance(expected, list):
        return (len(actual) == len(expected)
                and all(same_typed_value(a, b) for a, b in zip(actual, expected)))
    return actual == expected


def stage_id(value):
    if (not isinstance(value, str) or not value or value in (".", "..")
            or any(character in value for character in "/\\:\0")):
        raise ValueError("frame ID must be one safe path component")
    return value


def verify_settled_host(host, expected):
    if not isinstance(host, dict):
        raise ValueError("settled host must be an object")
    for boundary in ("before", "after"):
        actual = host.get(boundary)
        if (not isinstance(actual, dict) or set(actual) != set(expected) | {"binding_epoch"}
                or type(actual["binding_epoch"]) is not int or actual["binding_epoch"] < 0
                or not same_document_path(actual["path"], expected["path"])
                or any(not same_typed_value(actual[key], value)
                       for key, value in expected.items() if key != "path")):
            raise ValueError(f"settled host {boundary} state mismatch")
    if host["before"]["binding_epoch"] != host["after"]["binding_epoch"]:
        raise ValueError("settled host binding epoch mismatch")


def same_document_path(actual, expected):
    if not isinstance(actual, str) or "\0" in actual or not Path(actual).is_absolute():
        return False
    if actual == expected:
        return True
    recorded, wanted = Path(actual), Path(expected)
    try:
        return (os.path.normcase(recorded.name) == os.path.normcase(wanted.name)
                and recorded.parent.samefile(wanted.parent) and recorded.samefile(wanted))
    except FileNotFoundError:
        return False


def verify_artifacts(media, workspace):
    index = json.loads((media / "functional-stage-index.json").read_text(encoding="utf-8"))
    if index.get("schema") != "kle.functional-stage-index.v1" or index.get("input_origin") != "synthetic_raw_input":
        raise ValueError("unexpected functional stage index schema or origin")
    pairs = index.get("stage_pairs")
    if not isinstance(pairs, list) or len(pairs) != 5:
        raise ValueError("stage index must contain exactly five pairs")
    ids = []
    for stage, pair in zip(STAGES, pairs):
        if pair.get("semantic_stage") != stage:
            raise ValueError(f"unexpected stage order at {stage}")
        input_id = stage_id(pair.get("input_stage"))
        settled_id = stage_id(pair.get("settled_stage"))
        ids.extend((input_id, settled_id))
        for frame_id in (input_id, settled_id):
            record = json.loads((media / f"{frame_id}.forwarding.json").read_text(encoding="utf-8"))
            if record.get("schema") != "kle.functional-frame-forwarding.v2":
                raise ValueError(f"forwarding schema mismatch: {frame_id}")
            if record.get("stage_id") != frame_id:
                raise ValueError(f"forwarding stage ID mismatch: {frame_id}")
            if frame_id == settled_id:
                verify_settled_host(record.get("host", {}), expected_state(stage, workspace))
    if len(set(ids)) != 10:
        raise ValueError("the five pairs must contain ten unique actual frame IDs")


def verify_disk(workspace, originals):
    for name, content in originals.items():
        if (workspace / name).read_bytes() != content:
            raise ValueError(f"fixture source changed: {name}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target-dir", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    validate_args(args)
    return run_pipeline(args)


def run_pipeline(args):
    output = args.output
    output.mkdir()
    binaries, snapshots = build(args.target_dir, output)
    workspace = output / "workspace"
    workspace.mkdir()
    originals = {"document.md": ORIGINAL.encode(), "second.md": SECONDARY.encode()}
    for name, content in originals.items():
        (workspace / name).write_bytes(content)
    media = output / "media"
    result = run_logged(
        binaries["kle-storybook"],
        ["--motion-artifact", "--workspace-path", str(workspace), "--artifact-output", str(media), "--frames", "10"],
        output, "storybook", 1, snapshots,
    )
    if b"Error: Incomplete(MotionArtifact)" not in result.stderr:
        raise RuntimeError("Storybook stderr lacks exact Error: Incomplete(MotionArtifact)")
    verify_artifacts(media, workspace)
    verify_disk(workspace, originals)
    run_logged(
        binaries["katana-parity-check"],
        ["source-closure", "validate-functional-frames", "--artifact-dir", str(media)],
        output, "verifier", 0, snapshots,
    )
    verify_disk(workspace, originals)
    print("Diagnostic intake regression completed; producer remains Incomplete(MotionArtifact); synthetic only, not native or release evidence.")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError, RuntimeError, json.JSONDecodeError) as error:
        print(f"functional frame intake diagnostic failed: {error}", file=sys.stderr)
        raise SystemExit(1)
