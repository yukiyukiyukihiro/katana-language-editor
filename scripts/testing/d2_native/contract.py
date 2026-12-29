"""Pure validation shared by the driver and source-only unit candidates."""

import json
import re

REPO = "yukiyukiyukihiro/katana-language-editor"
NATIVE = "positive::v2_p2_distinct_copy_frames_use_real_clipboard_and_readback"
ROOT_TARGET = "workspace_projection_candidate"
HOST_TARGET = "kle_storybook_host"
JOB = "D2 Native Copy"
STEPS = ("checkout-provenance", "native-execution", "native-verification")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def keys(value, expected):
    require(type(value) is dict and set(value) == set(expected), "invalid JSON fields")


def strict_json(raw):
    def pairs(items):
        result = {}
        for key, value in items:
            require(key not in result, "duplicate JSON field")
            result[key] = value
        return result

    def invalid(value):
        raise ValueError(f"non-finite JSON number: {value}")

    return json.loads(raw, object_pairs_hook=pairs, parse_constant=invalid)


def positive(value):
    require(type(value) is int and value > 0, "expected positive integer")
    return value


def decimal(value):
    require(type(value) is str and re.fullmatch(r"[1-9][0-9]*", value), "invalid decimal")
    return positive(int(value))


def frames(value):
    keys(value, ("schema", "frames"))
    require(value["schema"] == "kle.d2.native-copy.frames.v1", "invalid frame schema")
    require(type(value["frames"]) is list and len(value["frames"]) == 2, "two frames required")
    for index, frame in enumerate(value["frames"]):
        expected = dict(frame_index=index, sentinel_verified=True, selection_anchor=3,
                        selection_focus=2, selected_text="c", copy_verified=True,
                        effects=1, applied=1, state_unchanged=True, filesystem_unchanged=True)
        keys(frame, expected)
        require(all(type(frame[k]) is type(v) and frame[k] == v
                    for k, v in expected.items()), "frame value/type mismatch")
    return value


def base_ids(manifest):
    keys(manifest, ("schema", "groups"))
    require(manifest["schema"] == "kle.d2.base25.v1", "invalid base manifest")
    ids = []
    for group in manifest["groups"]:
        keys(group, ("package", "target", "prefix", "source", "original_sha256", "tests"))
        require(re.fullmatch(r"[a-f0-9]{64}", group["original_sha256"]), "invalid original hash")
        ids.extend((group["target"], group["prefix"] + name) for name in group["tests"])
    require(len(ids) == len(set(ids)) == 25 and (ROOT_TARGET, NATIVE) in ids,
            "base must contain exactly original 25 unique IDs")
    return set(ids)


def supplements(value, base):
    from .supplement_policy import select
    return select(value, base, "Darwin")[0]


def partition(inventory, native_present):
    require(len(inventory) == len(set(inventory)), "duplicate inventory identity")
    matches = [row for row in inventory if NATIVE in row[1]]
    require(matches == [(ROOT_TARGET, NATIVE)] if native_present else not matches,
            "native substring must match only the one fixed target/ID")
    return set(inventory) - set(matches)


def join(base, normal, native, extra):
    require(native == {(ROOT_TARGET, NATIVE)} and not normal & native, "invalid partition")
    require(normal & base == base - native and (normal | native) & base == base,
            "base24/native1 do not reconstruct original25")
    require(extra and extra <= normal and not extra & base, "missing/displaced supplements")


def qualify(env, system, sha):
    required = {
        "GITHUB_ACTIONS": "true", "GITHUB_REPOSITORY": REPO,
        "RUNNER_OS": "macOS", "RUNNER_ENVIRONMENT": "github-hosted",
        "KLE_D2_NATIVE_ISOLATED": "1", "KLE_D2_NATIVE_RUNNER_OS": "macOS",
        "KLE_D2_NATIVE_RUNNER_ENVIRONMENT": "github-hosted",
        "KLE_D2_NATIVE_STEP": "native-copy", "KLE_D2_NATIVE_EXPECTED_SHA": sha,
        "GITHUB_SHA": sha,
    }
    require(system == "Darwin" and re.fullmatch(r"[0-9a-f]{40}", sha), "not native Mac checkout")
    require(all(env.get(k) == v for k, v in required.items()), "native step not qualified")
    return decimal(env.get("GITHUB_RUN_ID")), decimal(env.get("GITHUB_RUN_ATTEMPT"))


def qualify_verification(env, system, sha, run_id, attempt):
    """Receipt再検査はclipboard実行権限や専用実行markerを要求しない。"""
    require(system == "Darwin" and re.fullmatch(r"[0-9a-f]{40}", sha),
            "in-job verification requires Mac checkout")
    required = {"GITHUB_ACTIONS": "true", "GITHUB_REPOSITORY": REPO,
                "RUNNER_OS": "macOS", "RUNNER_ENVIRONMENT": "github-hosted", "GITHUB_SHA": sha}
    require(all(env.get(key) == value for key, value in required.items()),
            "in-job verification not on hosted Mac")
    positive(run_id)
    positive(attempt)
    require(decimal(env.get("GITHUB_RUN_ID")) == run_id and
            decimal(env.get("GITHUB_RUN_ATTEMPT")) == attempt,
            "in-job verification run/attempt mismatch")
