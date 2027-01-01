"""Strict native IME marker and artifact receipt extraction."""

import re

from d2_native.contract import require, strict_json
from d2_native.source import packed
from kle_host_workflow_logs import PROOF_MARKERS, proof_like, records


MARKER = "KLE_NATIVE_IME_PROVENANCE_V1="
VERIFY_STEP = "Verify native IME evidence"
UPLOAD_STEP = "Upload native IME evidence"
RECEIPT = re.compile(
    r"Artifact (?P<name>.+) has been successfully uploaded! "
    r"Final size is [1-9][0-9]* bytes\. Artifact ID is (?P<id>[1-9][0-9]*)\.?"
)


def _canonical(encoded):
    require(type(encoded) is str and encoded, "missing native IME marker JSON")
    try:
        value = strict_json(encoded)
    except (TypeError, ValueError):
        raise ValueError("invalid native IME marker JSON")
    require(type(value) is dict, "native IME marker must be an object")
    require(packed(value).decode("ascii") == encoded, "noncanonical native IME marker JSON")
    return encoded


def log_proof(raw, job_name, artifact_name):
    """Return the sole upload ID and the sole canonical marker payload."""
    text = raw.decode("utf-8")
    require(not any(marker in text for marker in PROOF_MARKERS), "foreign native IME marker")
    marker, artifact_id = [], []
    for _, step, body in records(raw, job_name, additional_markers=(MARKER,)):
        has_marker = MARKER in body
        receipt = RECEIPT.fullmatch(body)
        require(not (has_marker and receipt), "mixed native IME proof line")
        if has_marker:
            require(step == VERIFY_STEP and body.startswith(MARKER),
                    "native IME marker is misplaced or malformed")
            marker.append(_canonical(body[len(MARKER):]))
            continue
        if receipt is not None:
            require(marker, "native IME receipt precedes marker")
            require(step == UPLOAD_STEP and receipt["name"] == artifact_name,
                    "native IME receipt is misplaced or malformed")
            artifact_id.append(int(receipt["id"]))
            continue
        require(not proof_like(body), "malformed native IME upload receipt")
    require(len(marker) == 1, "expected exactly one native IME marker")
    require(len(artifact_id) == 1, "expected exactly one native IME upload receipt")
    return artifact_id[0], marker[0]
