import re
from collections.abc import Iterator
from parity_test_log_core import (
    _COUNT, _DETAIL, _ID, _IGNORED, _PRELUDE, _RERUN, _ROW, _RUN, _SLOW, _SUMMARY,
    _TARGETS,
    _failure_index, _lines, _nonblank,
)

def observed_failures(log: bytes) -> dict[str, list[str]]:
    """Return only observed FAILED rows; never infer a complete or clean run."""
    observed, _ = _scan_observed(log)
    return {name: [test_id.decode("ascii") for test_id in sorted(ids)]
            for name, ids in observed.items() if ids}


def interrupted_test(log: bytes) -> tuple[str, str]:
    """Propose an exact replay only for an interrupted row in an active harness."""
    _, active = _scan_observed(log)
    tail = log.rsplit(b"\n", 1)[-1]
    row = re.fullmatch(rb"test (" + _ID + rb") \.\.\. (?:ok|FAILED)?", tail)
    if active is None or row is None:
        raise ValueError("interrupted full suite has no identifiable exact case; diagnose its raw log first")
    return active, row[1].decode("ascii")


def _scan_observed(log: bytes) -> tuple[dict[str, set[bytes]], str | None]:
    lines = _lines(log, strict=False)
    observed: dict[str, set[bytes]] = {}
    line = _nonblank(lines)
    while _PRELUDE.fullmatch(line):
        line = _nonblank(lines)
    while match := _RUN.fullmatch(line):
        name = match[1].decode("ascii")
        count = _COUNT.fullmatch(_nonblank(lines))
        if name in observed or count is None:
            break
        failed: set[bytes] = set()
        observed[name] = failed
        line, completed = _observed_rows(lines, failed)
        if not line and completed < int(count[1]):
            return observed, name
        if failed and line == b"failures:":
            try:
                line = _failure_index(lines, failed)
            except ValueError:
                break
        if not _SUMMARY.fullmatch(line):
            break
        line = _nonblank(lines)
        if failed and line == _RERUN + _TARGETS[name]:
            line = _nonblank(lines)
    return observed, None


def _observed_rows(lines: Iterator[bytes], failed: set[bytes]) -> tuple[bytes, int]:
    completed = 0
    while line := _nonblank(lines):
        if row := _ROW.fullmatch(line):
            completed += 1
            if row[2] == b"FAILED":
                failed.add(row[1])
        elif _IGNORED.fullmatch(line):
            completed += 1
        elif not _SLOW.fullmatch(line):
            break
    return line, completed
