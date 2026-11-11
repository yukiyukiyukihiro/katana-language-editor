"""Guarded actual-I/O producer; its result is provisional until outer postflight."""

import argparse
import sys
from pathlib import Path

from workspace_content_oracle_run import run_comparison

from .build import build_pair, native_host, require_environment
from .channel import receive_context
from .common import ROOT, fixed_frame, write_json
from .identity import verify_lineage
from .ownership import OwnerSession
from .platforms import require_controller_platform
from .snapshots import check_files, check_sources


def produce(root, frame, controller_fd):
    require_controller_platform()
    root, frame = fixed_frame(root, frame)
    lease, identities = receive_context(root, frame, controller_fd)
    verify_lineage(lease, identities)
    require_environment(root)
    check_files(root, frame, lease)
    owner = OwnerSession(frame, lease, identities)
    owner.check()
    try:
        check_sources(root, frame, lease, "producer-admission", owner)
        context = {key: lease[key] for key in (
            "run_nonce", "toolchain", "source_snapshot_sha256", "root_lock_sha256",
            "oracle_lock_sha256")}
        context["target_triple"] = native_host(root, frame, lease, owner)
        receipts, ids, outputs, invocations, codes, snapshots = build_pair(
            root, frame, lease, context, owner)
        result = run_comparison(root, frame, context, receipts, ids, outputs,
                                invocations, codes, snapshots, lease["deadline_monotonic"],
                                before_launch=owner.check)
        check_sources(root, frame, lease, "producer-post-comparison", owner)
        write_json(frame / "comparison.provisional.json", result)
        return result
    except BaseException as error:
        owner.recover(error)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--frame", required=True, type=Path)
    parser.add_argument("--controller-fd", required=True, type=int)
    args = parser.parse_args()
    try:
        produce(ROOT, args.frame, args.controller_fd)
    except Exception as error:
        print(f"producer refused: {error}", file=sys.stderr)
        raise SystemExit(2) from error
