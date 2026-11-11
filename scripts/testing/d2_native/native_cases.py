"""Closed L/A domains, independent of runtime inventory or receipt input."""

from .contract import NATIVE, ROOT_TARGET, keys, require
from .source import digest, packed

APP_ID = "window::native_copy::d07_app_copy_repeats_with_real_system_clipboard"
APP_TARGET = "kle_storybook"
CASES = (
    dict(case_id="L", package="kle-storybook", target=ROOT_TARGET, test_id=NATIVE, scope="root", label="native",
         kind="test", source="tests/workspace_projection_candidate.rs",
         child_path="evidence/legacy-frames.json", lock_schema="kle.d2.native-copy.lock.v1", limit=8192),
    dict(case_id="A", package="kle-storybook", target=APP_TARGET, cargo_target="kle-storybook",
         test_id=APP_ID, scope="app", label="native-app",
         kind="bin", source="src/main.rs", child_path="evidence/app-frames.json",
         lock_schema="kle.d3.app-native-copy.lock.v1", limit=65536),
)
PAIRS = {(row["target"], row["test_id"]) for row in CASES}
MANIFEST_SHA256 = digest(packed(CASES))


def required(system):
    require(system in ("Darwin", "Linux", "Windows"), "unknown native compile OS")
    return PAIRS if system == "Darwin" else set()


def partition(rows, system, scope):
    require(len(rows) == len(set(rows)), "duplicate native inventory")
    domains = {"root": {"L"}, "app": {"A"}, "host": set(),
               "all": {"L", "A"}, "coverage": {"L", "A"}}
    require(scope in domains, "unknown native partition scope")
    expected = {(c["target"], c["test_id"]) for c in CASES if c["case_id"] in domains[scope]}
    expected &= required(system)
    matches = {row for row in rows if any(c["test_id"] in row[1] for c in CASES)}
    require(matches == expected, "native exact pair partition mismatch")
    return set(rows) - matches


def partition_record(system):
    present = required(system)
    return dict(required_ids=sorted(present), compile_absent_ids=sorted(PAIRS - present))


def validate_partition(value, system):
    from .receipt_shapes import identities
    keys(value, ("required_ids", "compile_absent_ids"))
    present = required(system)
    require(identities(value["required_ids"]) == present and
            identities(value["compile_absent_ids"]) == PAIRS - present, "native cfg partition mismatch")
