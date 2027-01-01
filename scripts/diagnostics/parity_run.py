"""CLI boundary for source-bound exact parity replays."""

import argparse
import json
import os
from pathlib import Path
import subprocess
import sys

from parity_run_core import (
    CARGO, HARNESSES, ROOT, STATE, combined_listing, digest, exclusive,
    identities, legacy_failures, load_previous, valid_exact, write_json,
)
from parity_run_core import capture
from parity_timing import capture_timed
from parity_run_runner import Run


def status_message(directory: Path) -> str:
    latest = directory / "latest.json"
    if latest.exists():
        return latest.read_text(encoding="utf-8").rstrip("\n")
    registration = directory / "legacy.json"
    if not registration.exists():
        return "No recorded run."
    failures = legacy_failures(directory)
    return json.dumps(
        {"phase": "legacy-collected", "registration": str(registration), "known_failures": failures},
        ensure_ascii=False, indent=2, sort_keys=True,
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("run", "status", "register-legacy"))
    parser.add_argument("paths", nargs="*", type=Path)
    args = parser.parse_args()
    if len(args.paths) != (2 if args.action == "register-legacy" else 0):
        parser.error("register-legacy needs a result directory and compiler listing; other actions take no paths")
    try:
        if args.action == "status":
            print(status_message(STATE))
            return 0
        if args.action == "register-legacy":
            output, listing = (path.resolve(strict=True) for path in args.paths)
            if not output.is_dir() or not (output / "full_pc.log").is_file():
                raise ValueError("expected an existing full parity log")
            combined_listing(listing.read_bytes())
            with exclusive(STATE):
                registered = STATE / "legacy.json"
                if registered.exists() or (STATE / "latest.json").exists():
                    raise ValueError("previous run is already registered")
                write_json(registered, dict(
                    output=str(output), listing=str(listing),
                    listing_sha256=digest(listing),
                ))
            return 0
        scratch = Path(os.environ["RUST_VERIFY_SCRATCH_DIR"]).resolve(strict=True)
        target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
        if (target != scratch / "target" or scratch.is_relative_to(ROOT)
                or os.environ.get("CARGO_BUILD_JOBS") != "1"):
            raise ValueError("use the dedicated rust-verify target outside the checkout with one build job")
        with exclusive(STATE) as lease:
            run = Run(ROOT, STATE, lease)
            print(f"Parity verification evidence: {run.output}", flush=True)
            try:
                return 0 if run.execute(target) else 1
            except (ValueError, OSError, subprocess.SubprocessError) as error:
                run.report("blocked", reason=str(error))
                raise
    except (KeyError, ValueError, OSError, subprocess.SubprocessError) as error:
        print(f"Parity verification: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
