
import os
import sys

_TRACE_ENABLED = len(sys.argv) > 1 and sys.argv[1] == "--trace-phases"
if _TRACE_ENABLED:
    del sys.argv[1]
    _TRACE = open(3, "w", encoding="ascii", buffering=1, closefd=False)
    _TRACE_CALL = os.environ.get("KLE_PHASE_CALL_ID")
    if not _TRACE_CALL or not all(
        char.isascii() and (char.isalnum() or char in "._-")
        for char in _TRACE_CALL
    ):
        raise ValueError("KLE_PHASE_CALL_ID is required and must be ASCII alphanumeric, dot, underscore, or hyphen")
    _TRACE.write(f"call={_TRACE_CALL} phase=python-after-bootstrap-before-common-import pid={os.getpid()}\n")
    _TRACE.flush()
else:
    _TRACE = None


def trace_phase(name: str) -> None:
    if _TRACE is not None:
        _TRACE.write(f"call={_TRACE_CALL} phase={name} pid={os.getpid()}\n")
        _TRACE.flush()

import argparse
import base64
import datetime as dt
import json
import math
import os
from pathlib import Path
import re
import stat
import subprocess
import sys
import time
from typing import Sequence

trace_phase("python-after-common-imports")


ROOT = Path("/Users/hiroyuki_furuno/works/private/katana-language-editor")
TARGET = ROOT / "tmp" / "acceptance" / "kle-owned-runtime-build-20261022"
SAMPLE_BUDGET_SECONDS = 1.0
MAX_DU_ATTEMPTS = 3
MAX_OUTPUT_BYTES = 1024 * 1024
MAX_FIELD = sys.maxsize
DU_LIMIT = re.compile(rb"([0-9]{1,19})\t" + re.escape(os.fsencode(TARGET)) + rb"\n?\Z")
SAMPLE_ID = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,79}\Z")
IDENTITY_TOKEN = re.compile(r"(0|[1-9][0-9]{0,18}):(0|[1-9][0-9]{0,18})\Z")
DF_HEADERS = {
    tuple(header.split())
    for header in (
        b"Filesystem 1024-blocks Used Available Capacity Mounted on",
        b"Filesystem 1024-blocks Used Available Capacity iused ifree %iused Mounted on",
        b"Filesystem 1K-blocks Used Available Use% Mounted on",
    )
}


class MeasurementError(Exception):
    """測定または必須の監査記録に失敗した。"""


def utc_now() -> str:
    return dt.datetime.now(dt.timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")


def emit_error(message: str) -> int:
    print(json.dumps({"error": message}, ensure_ascii=True), file=sys.stderr)
    return 1


def write_json_exclusive(directory: Path, sample_id: str, kind: str, attempt: int, record: dict[str, object]) -> None:
    path = directory / f"{sample_id}-{kind}-{attempt}.json"
    payload = (json.dumps(record, sort_keys=True, ensure_ascii=True) + "\n").encode("ascii")
    trace_phase(f"audit-before-open-{kind}-{attempt}")
    with path.open("xb") as stream:
        stream.write(payload)
        stream.flush()
        os.fsync(stream.fileno())
    trace_phase(f"audit-after-fsync-{kind}-{attempt}")


def output_fields(raw: bytes | None) -> dict[str, object]:
    value = raw or b""
    fields: dict[str, object] = {"stdout_b64": base64.b64encode(value).decode("ascii")}
    try:
        decoded = value.decode("utf-8", errors="strict")
    except UnicodeDecodeError:
        fields["stdout_utf8"] = None
    else:
        if all(char.isprintable() or char in "\r\n\t" for char in decoded):
            fields["stdout_utf8"] = decoded
        else:
            fields["stdout_utf8"] = None
    return fields


def capture_fields(stdout: bytes | None, stderr: bytes | None) -> dict[str, object]:
    result = output_fields(stdout)
    err = stderr or b""
    result["stderr_b64"] = base64.b64encode(err).decode("ascii")
    try:
        decoded = err.decode("utf-8", errors="strict")
    except UnicodeDecodeError:
        result["stderr_utf8"] = None
    else:
        result["stderr_utf8"] = decoded if all(c.isprintable() or c in "\r\n\t" for c in decoded) else None
    return result


def validate_deadline(token: str) -> float:
    try:
        deadline = float(token)
    except ValueError as exc:
        raise MeasurementError("invalid deadline token") from exc
    if not math.isfinite(deadline) or deadline <= time.monotonic():
        raise MeasurementError("deadline expired or invalid")
    return deadline


def require_within_deadlines(block_deadline: float, original_deadline: float) -> None:
    """監査書き込み後も含め、両方の期限内であることを要求する。"""
    now = time.monotonic()
    if now > block_deadline or now > original_deadline:
        raise MeasurementError("measurement or audit exceeded its deadline")


def remaining(args: argparse.Namespace) -> int:
    """既存期限までの残時間を上限付きで返し、新しい期限は作らない。"""
    try:
        deadline = float(args.deadline)
    except ValueError as exc:
        raise MeasurementError("invalid deadline token") from exc
    maximum = args.maximum
    if not math.isfinite(deadline):
        raise MeasurementError("deadline token must be finite")
    if not math.isfinite(maximum) or maximum <= 0 or maximum > 600:
        raise MeasurementError("maximum must be finite and greater than 0 and at most 600")
    seconds_left = deadline - time.monotonic()
    if seconds_left <= 0:
        raise MeasurementError("deadline expired")
    trace_phase("remaining-print-before")
    print(min(maximum, seconds_left))
    trace_phase("remaining-print-returned")
    return 0
