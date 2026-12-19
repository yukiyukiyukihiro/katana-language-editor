"""Strict gh tab-column records; continuations are output, never proof."""

import re
from datetime import datetime

from d2_native.contract import require
from d2_native.job_logs import STAMP

RECEIPT = re.compile(r"Artifact .+ has been successfully uploaded!")
PROOF_MARKERS = ("KLE_HOST_EFFECT_PROVENANCE_V1=",)


def proof_like(body):
    return any(marker in body for marker in PROOF_MARKERS) or RECEIPT.search(body) is not None


def records(raw, expected_job, *, additional_markers=()):
    markers = (*PROOF_MARKERS, *additional_markers)
    previous_step, seen_steps = None, set()
    for index, row in enumerate(raw.decode("utf-8").removesuffix("\n").split("\n")):
        row = row.removesuffix("\r")
        if index == 0:
            row = row.removeprefix("\ufeff")
        columns = row.split("\t", 2)
        require(len(columns) == 3 and columns[0] == expected_job,
                "ambiguous job/step log attribution")
        step, body = columns[1:]
        require(bool(step.strip()) and step != "UNKNOWN STEP", "unknown or empty log step")
        segment_start = step != previous_step
        if segment_start:
            require(step not in seen_steps, "log step segment reopened or out of order")
            seen_steps.add(step)
            previous_step = step
            body = body.removeprefix("\ufeff")
        require("\ufeff" not in body, "unexpected log BOM outside step segment start")
        stamp = STAMP.fullmatch(body)
        if stamp is None:
            require(not segment_start, "log step segment starts without a timestamp")
            require(not any(marker in body for marker in markers) and
                    RECEIPT.search(body) is None,
                    "proof in an untimestamped continuation")
            continue
        if any(marker in stamp[1] for marker in markers) or RECEIPT.search(stamp[1]):
            datetime.fromisoformat(body.split(" ", 1)[0])
        yield index, step, stamp[1]


def upload_id(raw, job, step, name, *, predecessor=None):
    pattern = re.compile(rf"Artifact {re.escape(name)} has been successfully uploaded! "
                         r"Final size is [1-9][0-9]* bytes\. Artifact ID is ([1-9][0-9]*)\.?")
    matches = []
    previous_validated = predecessor is None
    for _, actual_step, body in records(raw, job):
        if actual_step == predecessor:
            previous_validated = True
        if not proof_like(body):
            continue
        require(not any(marker in body for marker in PROOF_MARKERS), "unexpected source proof marker")
        if actual_step == step or name in body:
            match = pattern.fullmatch(body)
            require(match is not None and actual_step == step, "malformed or misplaced source upload proof")
            require(previous_validated, "source upload proof precedes total mapping validation")
            matches.append(int(match[1]))
    require(len(matches) == 1, "expected exactly one reviewed source upload receipt")
    return matches[0]
