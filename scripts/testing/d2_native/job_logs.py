"""Strict official gh tab3-column log provenance extraction."""

import re

from .contract import REPO, positive, require, strict_json
from .provenance import MARKER, validate
from .source import packed

STAMP = re.compile(r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?Z (.*)$")


def log_command(run_id, job_id, attempt):
    for value in (run_id, job_id, attempt):
        positive(value)
    return ["gh", "run", "view", str(run_id), "--repo", "github.com/" + REPO,
            "--job", str(job_id), "--attempt", str(attempt), "--log"]


def extract(raw, exit_code, job_name, expected):
    require(type(exit_code) is int and exit_code == 0, "job log process failed")
    rows = raw.decode("utf-8", errors="strict").splitlines()
    require(rows, "missing actual job log")
    records = []
    for index, row in enumerate(rows):
        columns = row.removeprefix("\ufeff").split("\t", 2) if index == 0 else row.split("\t", 2)
        require(len(columns) == 3 and columns[0] == job_name and columns[1], "ambiguous job/step log")
        payload = columns[2].removeprefix("\ufeff") if index == 0 else columns[2]
        timestamp = STAMP.fullmatch(payload)
        require(timestamp is not None, "missing log timestamp")
        body = timestamp[1].removeprefix("\ufeff") if index == 0 else timestamp[1]
        require("\ufeff" not in body, "unexpected log BOM")
        if MARKER in body:
            require(columns[1] == "checkout-provenance" and body.startswith(MARKER),
                    "marker is not attributed to provenance step/output")
            encoded = body[len(MARKER):]
            value = validate(strict_json(encoded))
            require(packed(value).decode("ascii") == encoded, "noncanonical provenance JSON")
            records.append(value)
    require(len(records) == 1 and records[0] == expected, "missing/duplicate/forged provenance record")
    return records[0]
