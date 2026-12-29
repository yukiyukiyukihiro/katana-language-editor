"""Pure hosted host-effect log and workflow-shape checks."""

import json
import re

from d2_native.contract import positive, require
from kle_host_workflow_logs import records as log_records, proof_like


WORKFLOW = ".github/workflows/kle-host-effect.yml"
JOB_NAME = "KLE Host Effect"
LEGACY_FORMAT = "legacy"
DOCUMENT_FORMAT = "collapse-document-v1"
UNGROUP_FORMAT = "tab-ungroup-v1"
TRANSFER_FORMAT = "tab-transfer-v1"
POSITION_FORMAT = "tab-position-reorder-v1"
DOCUMENT_MEMBER = DOCUMENT_FORMAT + ".json"
FORMAT_STEPS = {
    LEGACY_FORMAT: "Select legacy diagnostic archive",
    DOCUMENT_FORMAT: "Select collapse document diagnostic archive",
    UNGROUP_FORMAT: "Select tab ungroup diagnostic archive",
    TRANSFER_FORMAT: "Select tab transfer diagnostic archive",
    POSITION_FORMAT: "Select tab position reorder diagnostic archive",
}
STEP_ORDER = (
    "Checkout KLE",
    "Capture host effect",
    "Verify host effect",
    "Upload host effect artifact",
)
RUNNERS = {
    "linux": "ubuntu-latest",
    "macos": "macos-latest",
    "windows": "windows-latest",
}
ARTIFACT_PREFIX = "kle-host-effect"
UPLOAD = re.compile(
    r"Artifact (?P<name>kle-host-effect-[1-9][0-9]*-[1-9][0-9]*-(?:linux|macos|windows)) "
    r"has been successfully uploaded! Final size is [1-9][0-9]* bytes\. "
    r"Artifact ID is (?P<id>[1-9][0-9]*)\.?",
)
PROVENANCE_MARKER = "KLE_HOST_EFFECT_PROVENANCE_V1="


def artifact_name(run_id, attempt, profile):
    return f"{ARTIFACT_PREFIX}-{run_id}-{attempt}-{profile}"


def job(jobs, run_id, attempt, trigger_sha, profile):
    require(type(jobs) is list and all(type(item) is dict for item in jobs),
            "invalid host-effect jobs")
    matches = [item for item in jobs if item.get("name") == f"{JOB_NAME} ({profile})"]
    require(len(matches) == 1, "missing/duplicate host-effect job")
    selected = matches[0]
    positive(selected.get("id"))
    require(type(selected.get("run_id")) is int and selected["run_id"] == run_id and
            type(selected.get("run_attempt")) is int and selected["run_attempt"] == attempt and
            selected.get("head_sha") == trigger_sha and selected.get("status") == "completed" and
            selected.get("conclusion") == "success", "host-effect job run mismatch or failure")
    require(selected.get("labels") == [RUNNERS[profile]] and
            selected.get("runner_group_name") == "GitHub Actions",
            "host-effect runner profile mismatch")
    steps, positions, numbers = selected.get("steps"), [], []
    require(type(steps) is list, "missing host-effect steps")
    for name in STEP_ORDER:
        found = [(index, step) for index, step in enumerate(steps)
                 if type(step) is dict and step.get("name") == name]
        require(len(found) == 1 and found[0][1].get("status") == "completed" and
                found[0][1].get("conclusion") == "success",
                "host-effect step missing/failed/duplicate")
        numbers.append(positive(found[0][1].get("number")))
        positions.append(found[0][0])
    require(positions == sorted(set(positions)) and numbers == sorted(set(numbers)),
            "host-effect steps out of order")
    return selected


def uploaded_id(raw_log, expected_job, expected_name):
    records, markers, upload_positions = [], [], []
    for index, step, body in log_records(raw_log, expected_job):
        match = UPLOAD.fullmatch(body)
        if proof_like(body) and match is None and PROVENANCE_MARKER not in body:
            raise ValueError("malformed host upload proof")
        if PROVENANCE_MARKER in body:
            require(body.startswith(PROVENANCE_MARKER) and step == STEP_ORDER[2],
                    "host-effect provenance outside verification step")
            markers.append((index, logged_marker(body)))
        if match:
            require(step == STEP_ORDER[-1], "artifact upload outside upload step")
            records.append((match.group("name"), int(match.group("id"))))
            upload_positions.append(index)
    matches = [artifact_id for name, artifact_id in records if name == expected_name]
    require(len(matches) == 1 and len(records) == 1,
            "job log does not prove one exact artifact upload")
    require(len(markers) == 1 and len(upload_positions) == 1 and
            markers[0][0] < upload_positions[0],
            "missing, misplaced, duplicate or mismatched host-effect provenance")
    return matches[0], markers[0][1]


def archive_format(steps):
    matches = [(index, step) for index, step in enumerate(steps)
               if type(step) is dict and step.get("name") in FORMAT_STEPS.values()]
    if not matches:
        return LEGACY_FORMAT
    names = {step["name"] for _, step in matches}
    historic = {FORMAT_STEPS[key] for key in (LEGACY_FORMAT, DOCUMENT_FORMAT)}
    allowed = (historic, {FORMAT_STEPS[key] for key in (LEGACY_FORMAT, DOCUMENT_FORMAT,
                                                        UNGROUP_FORMAT, TRANSFER_FORMAT)},
               set(FORMAT_STEPS.values()))
    require(len(matches) == len(names) and names in allowed,
            "missing or duplicate host-effect format step")
    capture = next((index, positive(step.get("number"))) for index, step in enumerate(steps)
                   if type(step) is dict and step.get("name") == STEP_ORDER[1])
    by_name = {name: key for key, name in FORMAT_STEPS.items()}
    selected, numbers = [], set()
    for index, step in matches:
        number = positive(step.get("number"))
        require(index < capture[0] and number < capture[1] and
                step.get("status") == "completed" and
                step.get("conclusion") in ("success", "skipped"),
                "invalid host-effect format step")
        numbers.add(number)
        if step["conclusion"] == "success":
            selected.append(by_name[step["name"]])
    if len(names) in (len(FORMAT_STEPS) - 1, len(FORMAT_STEPS)):
        require(len(numbers) == len(matches), "duplicate host-effect format step number")
    require(len(selected) == 1, "expected exactly one selected host-effect format")
    return selected[0]


def logged_marker(body):
    encoded = body[len(PROVENANCE_MARKER):]
    try:
        value = json.loads(encoded, object_pairs_hook=unique_json_pairs)
    except (json.JSONDecodeError, ValueError) as error:
        raise ValueError("invalid host-effect provenance JSON") from error
    require(type(value) is dict and json.dumps(value, sort_keys=True, separators=(",", ":")) == encoded,
            "noncanonical host-effect provenance JSON")
    return encoded


def unique_json_pairs(pairs):
    value = {}
    for key, item in pairs:
        require(key not in value, "duplicate host-effect provenance field")
        value[key] = item
    return value
