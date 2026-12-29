import json
import host_effect_join as join


RUN_ID, ATTEMPT, SHA = 42, 1, "a" * 40
SOURCE_ARGS = ("--input", "input.json", "--source-closure", "closure.json",
               "--branches", "branches.json", "--mapping", "mapping.json")
JUMP_FINGERPRINT = "sha256:" + "a" * 64
COLLAPSE_FINGERPRINT = "sha256:" + "b" * 64
EXPECTED = {
    "expected_leaf_id": "source-candidate:" + JUMP_FINGERPRINT,
    "expected_source_candidate_fingerprint": JUMP_FINGERPRINT,
}
UNGROUP_FORMAT = join.host_effect_github.UNGROUP_FORMAT
TRANSFER_FORMAT = join.host_effect_github.TRANSFER_FORMAT
POSITION_FORMAT = join.host_effect_github.POSITION_FORMAT


def _collapse_archive():
    files = dict.fromkeys(join.COLLAPSE_FIXED, b"{}")
    files[join.INDEX_PATH] = json.dumps({
        "schema": "kle.functional-deferred-tab-index.v1", "input_origin": "synthetic_raw_input",
        "input_stage": "input", "applied_stage": "applied", "settled_stage": "settled",
    }).encode()
    for stage in ("input", "applied", "settled"):
        files[f"evidence/{stage}.png"] = b"png"
        files[f"evidence/{stage}.forwarding.json"] = b"{}"
        files[f"evidence/{stage}.manifest.json"] = b"{}"
    return files


def _profiles(jumps=("macos", "windows", "linux")):
    profiles = {}
    for key in ("macos", "windows", "linux"):
        files = _jump_archive() if key in jumps else _collapse_archive()
        fingerprint = JUMP_FINGERPRINT if key in jumps else COLLAPSE_FINGERPRINT
        files["host-effect.json"] = json.dumps({
            "leaf_id": "source-candidate:" + fingerprint,
            "source_candidate_fingerprint": fingerprint,
            "source_closure_sha256": "sha256:" + "c" * 64,
            "mapping_sha256": "sha256:" + "d" * 64,
        }).encode()
        number = len(profiles) + 1
        profiles[key] = dict(repository=join.host_effect_github.REPO,
                             workflow=join.host_effect_github.WORKFLOW, workflow_id=10,
                             run_id=RUN_ID, run_attempt=ATTEMPT, candidate_sha=SHA,
                             runner_profile=key, runner=join.host_effect_github.RUNNERS[key],
                             job_id=100 + number, artifact_id=200 + number,
                             artifact_name=join.host_effect_github._artifact_name(RUN_ID, ATTEMPT, key),
                             artifact_digest="sha256:" + str(number) * 64,
                             archive_format=join.host_effect_github.LEGACY_FORMAT, files=files)
    return profiles


def _jump_archive():
    index = {
        "schema": "kle.functional-workspace-markdown-jump-index.v1",
        "input_origin": "synthetic_raw_input",
        "input_dimensions": [1200, 800],
        "settled_dimensions": [1000, 800],
    }
    return {
        "host-effect-plan.json": b"{}", "host-effect.json": b"{}",
        "evidence/functional-stage-index.json": json.dumps(index).encode(),
        "evidence/functional-source-binding.json": b"{}",
        "evidence/workspace-markdown-jump-effect.json": b"{}",
        "evidence/result-input.png": b"png",
        "evidence/result-input.forwarding.json": b"{}",
        "evidence/result-input.manifest.json": b"{}",
        "evidence/result-settled.png": b"png",
        "evidence/result-settled.forwarding.json": b"{}",
        "evidence/result-settled.manifest.json": b"{}",
    }


def _json_bytes(value):
    return json.dumps(value, ensure_ascii=False).encode("utf-8")


def _corrupt_profiles(field, invalid):
    profiles = _profiles()
    for record in profiles.values():
        files = record["files"]
        binding = json.loads(files["host-effect.json"])
        files["host-effect.json"] = json.dumps({**binding, field: invalid}).encode()
    return profiles


def _corrupt_profile(field, value):
    profiles = _profiles()
    files = profiles["linux"]["files"]
    binding = json.loads(files["host-effect.json"])
    files["host-effect.json"] = json.dumps({**binding, field: value}).encode()
    return profiles
