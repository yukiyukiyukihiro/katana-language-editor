"""Shared canonical input handling for hosted Storybook diagnostics."""

import hashlib
import re
import subprocess
from pathlib import Path

from d2_native.contract import keys, require, strict_json

ROOT = Path(__file__).resolve().parents[2]
MAPPING_PATH = "docs/v0-1-0-generic-interaction-mapping.json"
MAPPING_NAME = "generic-interaction-mapping.json"
INPUTS = {
    "--input": "leaf-manifest.json",
    "--source-closure": "source-closure.json",
    "--branches": "branch-catalog.json",
    "--mapping": MAPPING_NAME,
}
REVIEWED_MEMBERS = set(INPUTS.values()) | {
    "action-origins.json", "source-derived-native-target.json", "context-menu-target-manifest.json",
}
CARGO_CLOSURE = ["cargo", "run", "--locked", "-p", "katana-parity-check", "--", "source-closure"]
UNGROUP_CASE = "tab-drag-same-position-ungroup"
TRANSFER_CASE = "tab-drag-same-position-group-transfer"
POSITION_CASE = "tab-drag-different-position-ungroup"


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def checked_in_mapping():
    try:
        raw = git("show", f"HEAD:{MAPPING_PATH}")
    except subprocess.CalledProcessError as exc:
        raise ValueError("KLE readiness: checked-in total reviewed mapping is missing") from exc
    require(raw, "KLE readiness: checked-in total reviewed mapping is empty")
    return raw


def validate_reviewed_files(files, checked_mapping):
    require(set(files) == REVIEWED_MEMBERS, "reviewed source artifact member set is not exact")
    require(all(type(value) is bytes and value for value in files.values()),
            "reviewed source artifact contains an empty or invalid input")
    require(bool(checked_mapping) and digest(files[MAPPING_NAME]) == digest(checked_mapping),
            "reviewed mapping SHA-256 differs from the checked-in total mapping")


def digest(raw):
    return "sha256:" + hashlib.sha256(raw).hexdigest()


def input_args(root):
    return [token for option, name in INPUTS.items() for token in (option, str(root / name))]


def profile_args(source_args, profile, run_id):
    return [*source_args, "--profile-id", profile, "--run-id", str(run_id)]


def closure(command, *args, capture=False):
    result = subprocess.run([*CARGO_CLOSURE, command, *args], cwd=ROOT, check=True,
                            stdout=subprocess.PIPE if capture else None)
    return result.stdout


def parse_selection(raw):
    identity = strict_json(raw)
    keys(identity, ("expected_leaf_id", "expected_source_candidate_fingerprint"))
    candidate = identity["expected_source_candidate_fingerprint"]
    require(type(candidate) is str and re.fullmatch("sha256:[0-9a-f]{64}", candidate) is not None,
            "selector returned an invalid candidate fingerprint")
    require(identity["expected_leaf_id"] == "source-candidate:" + candidate,
            "selector returned an invalid host-effect leaf")
    return identity


def select(source_args, profile, run_id, *, case=None):
    args = profile_args(source_args, profile, run_id)
    if case is None:
        return parse_selection(closure("select-host-effect-collapse", *args, capture=True))
    require(case in (UNGROUP_CASE, TRANSFER_CASE, POSITION_CASE),
            "unsupported hosted host-effect case")
    return parse_selection(closure("select-host-effect-stage", *args, "--case", case, capture=True))


def require_agreement(selections):
    require(len(selections) == 3, "exactly three hosted selections are required")
    require(all(item == selections[0] for item in selections[1:]),
            "hosted host-effect selections disagree")
    return selections[0]
