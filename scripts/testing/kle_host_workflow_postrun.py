"""Authenticate a completed hosted collapse diagnostic; no release/native input claim."""

import argparse
import json
import tempfile
from pathlib import Path

import host_effect_join
import kle_host_workflow_inputs as inputs
from d2_native.contract import decimal, require
from d2_native.shapes import sha
from kle_host_workflow_reviewed import download_reviewed


def join(run_id, attempt, candidate):
    return host_effect_join.diagnostic_summary(collect_diagnostic_archives(run_id, attempt, candidate))


def collect_diagnostic_archives(run_id, attempt, candidate):
    """Keep the canonical selection and authenticated originals in one operation."""
    sha(candidate)
    require(inputs.git("rev-parse", "HEAD").decode("ascii").strip() == candidate,
            "local KLE checkout must match the dispatched candidate")
    require(not inputs.git("status", "--porcelain=v1", "--untracked-files=normal"),
            "post-run join requires a clean candidate checkout")
    mapping = inputs.checked_in_mapping()
    reviewed = download_reviewed(run_id, attempt, candidate)
    inputs.validate_reviewed_files(reviewed, mapping)
    with tempfile.TemporaryDirectory(prefix="kle-host-reviewed-") as directory:
        root = Path(directory)
        for name in inputs.INPUTS.values():
            (root / name).write_bytes(reviewed[name])
        source_args = inputs.input_args(root)
        selections = [inputs.select(source_args, profile, run_id)
                      for profile in host_effect_join.PROFILES.values()]
        identity = inputs.require_agreement(selections)
        # The uploaded host plan and record are not consulted until the expected identity exists.
        return host_effect_join.collect_diagnostic_archives(
            run_id, attempt, candidate, source_args, **identity,
        )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run-id", required=True, type=decimal)
    parser.add_argument("--attempt", required=True, type=decimal)
    parser.add_argument("--candidate", required=True)
    args = parser.parse_args()
    profiles = join(args.run_id, args.attempt, args.candidate)
    print(json.dumps({"scope": "synthetic Storybook component diagnostic", "profiles": profiles},
                     sort_keys=True))


if __name__ == "__main__":
    main()
