"""Parse pretty libtest records for local retry diagnostics, not admission.

The caller owns log provenance, exit status, and same-binary listings. An empty
observed_failures result says nothing about completion or success.
"""

from collections.abc import Iterator
from io import BytesIO
import re


_TARGETS = {
    "unittests src/main.rs": b"`-p katana-parity-check --bin katana-parity-check`",
    "tests/egui_reference_delete.rs": b"`-p katana-parity-check --test egui_reference_delete`",
}
_ID = rb"[A-Za-z_][A-Za-z_0-9]*(?:::[A-Za-z_][A-Za-z_0-9]*)*"
_NUMBER = rb"(0|[1-9][0-9]*)"
_RUN = re.compile(rb" *Running (unittests src/main\.rs|tests/egui_reference_delete\.rs) \([^\r\n]+\)")
_COUNT = re.compile(rb"running " + _NUMBER + rb" (test|tests)")
_ROW = re.compile(rb"test (" + _ID + rb")(?: - should panic)? \.\.\. (ok|FAILED)")
_IGNORED = re.compile(rb"test (" + _ID + rb")(?: - should panic)? \.\.\. ignored(?:, .+)?")
_SLOW = re.compile(rb"test (" + _ID + rb") has been running for over [1-9][0-9]* seconds")
_SUMMARY = re.compile(
    rb"test result: (ok|FAILED)\. " + _NUMBER + rb" passed; " + _NUMBER
    + rb" failed; " + _NUMBER + rb" ignored; " + _NUMBER + rb" measured; "
    + _NUMBER + rb" filtered out; finished in [0-9]+\.[0-9]+s"
)
_LIST_ROW = re.compile(rb"(" + _ID + rb"): test")
_LIST_SUMMARY = re.compile(_NUMBER + rb" (test|tests), 0 benchmarks")
_FAILURE_ID = re.compile(rb"    (" + _ID + rb")")
_DETAIL = re.compile(rb"---- (" + _ID + rb") (?:stdout|stderr) ----")
_PRELUDE = re.compile(rb"(?: +Compiling \S+ .+| +Finished `test` profile \[.+\] target\(s\) in .+)")
_RERUN = b"error: test failed, to rerun pass "


def _lines(log: bytes, *, strict: bool) -> Iterator[bytes]:
    for raw in BytesIO(log):
        if not raw.endswith(b"\n"):
            if strict:
                raise ValueError("unterminated log line")
            return
        line = raw[:-1].removesuffix(b"\r")
        if strict and any(marker in line for marker in (b"\r", b"\x00", b"\x1b")):
            raise ValueError("unexpected control byte in log")
        yield line


def _nonblank(lines: Iterator[bytes]) -> bytes:
    return next((line for line in lines if line), b"")


def _count(match: re.Match[bytes], expected: int) -> bool:
    return match[1] == str(expected).encode() and match[2] == (b"test" if expected == 1 else b"tests")


def parse_listing(log: bytes) -> set[str]:
    """Read one binary's complete, unfiltered libtest --list stdout."""
    lines = _lines(log, strict=True)
    ids: set[str] = set()
    for line in lines:
        row = _LIST_ROW.fullmatch(line)
        if row is None:
            if not line:
                line = next(lines, b"")
            summary = _LIST_SUMMARY.fullmatch(line)
            if summary and _count(summary, len(ids)) and next(lines, None) is None:
                return ids
            break
        test_id = row[1].decode("ascii")
        if test_id in ids:
            raise ValueError(f"duplicate listing ID: {test_id}")
        ids.add(test_id)
    raise ValueError("invalid or incomplete test listing")


def _failure_index(lines: Iterator[bytes], failed: set[bytes]) -> bytes:
    first = _nonblank(lines)
    if first == b"failures:":
        first = _nonblank(lines)
    elif _DETAIL.fullmatch(first):
        first = _after_details(lines, first, failed)
    seen = set()
    while row := _FAILURE_ID.fullmatch(first):
        if row[1] not in failed or row[1] in seen:
            raise ValueError("unknown or duplicate ID in failure index")
        seen.add(row[1])
        first = _nonblank(lines)
    if seen != failed:
        raise ValueError("failure index differs from test results")
    return first


def _after_details(lines: Iterator[bytes], line: bytes, failed: set[bytes]) -> bytes:
    # キャプチャされた出力を別ハーネスの実行記録として扱わない。
    headings = set()
    while line != b"failures:":
        heading = _DETAIL.fullmatch(line)
        if heading:
            if heading[1] not in failed or line in headings:
                raise ValueError("unknown or duplicate failure detail heading")
            headings.add(line)
        elif not headings or line.startswith((b"---- ", b"test result:", b"running ", _RERUN)) or (
            line.lstrip(b" ").startswith(b"Running ") or _ROW.fullmatch(line)
        ):
            raise ValueError("unexpected structural record inside failure details")
        line = next(lines, None)
        if line is None:
            raise ValueError("incomplete failure details")
    return _nonblank(lines)


def _parse_harness(lines: Iterator[bytes], expected: set[str], skipped: list[str] | None) -> list[str]:
    count = _COUNT.fullmatch(_nonblank(lines))
    if not count or not _count(count, len(expected)):
        raise ValueError("running test count differs from listing")
    seen: set[str] = set()
    failed: set[bytes] = set()
    while line := _nonblank(lines):
        row = _ROW.fullmatch(line) or _SLOW.fullmatch(line)
        if not row and skipped is not None:
            row = _IGNORED.fullmatch(line)
        if not row:
            break
        test_id = row[1].decode("ascii")
        if test_id not in expected or test_id in seen:
            raise ValueError(f"unknown or duplicate test ID: {test_id}")
        if row.re is _IGNORED and skipped is not None:
            skipped.append(test_id)
            seen.add(test_id)
        elif row.re is _ROW:
            seen.add(test_id)
            if row[2] == b"FAILED":
                failed.add(row[1])
    if seen != expected:
        raise ValueError("missing test results")
    if failed:
        if line != b"failures:":
            raise ValueError("missing failure index")
        line = _failure_index(lines, failed)
    summary = _SUMMARY.fullmatch(line)
    status = b"FAILED" if failed else b"ok"
    ignored = len(skipped or [])
    if not summary or summary.groups() != (
        status, str(len(seen) - len(failed) - ignored).encode(), str(len(failed)).encode(),
        str(ignored).encode(), b"0", b"0"
    ):
        raise ValueError("missing or inconsistent test summary")
    return [name.decode("ascii") for name in sorted(failed)]


def _check_trailer(
    line: bytes, lines: Iterator[bytes], failed_targets: list[bytes], *, required: bool,
) -> None:
    if not line and not required:
        return
    headers = {1: b"error: 1 target failed:", 2: b"error: 2 targets failed:"}
    if not line or line != headers.get(len(failed_targets)):
        raise ValueError("missing or invalid Cargo failure trailer")
    targets = [_nonblank(lines) for _ in failed_targets]
    if sorted(targets) != sorted(b"    " + target for target in failed_targets):
        raise ValueError("Cargo failure trailer names different targets")
    if _nonblank(lines):
        raise ValueError("unexpected text after Cargo failure trailer")


def parse_full(log: bytes, expected: dict[str, set[str]]) -> dict[str, list[str]]:
    """Return sorted failed IDs per fixed harness only after both reports reconcile."""
    return _reports(log, expected, None)


def ignored_replays(log: bytes, expected: dict[str, set[str]]) -> dict[str, list[str]]:
    skipped = {}
    if any(_reports(log, expected, skipped).values()) or not any(skipped.values()):
        raise ValueError("expected a complete report with ignored rows and no failures")
    return {name: rows for name, rows in skipped.items() if rows}


def _reports(log, expected, skipped):
    if expected.keys() != _TARGETS.keys():
        raise ValueError("expected listings must name both fixed harnesses")
    lines = _lines(log, strict=True)
    line = _nonblank(lines)
    while _PRELUDE.fullmatch(line):
        line = _nonblank(lines)
    result: dict[str, list[str]] = {}
    require_trailer = False
    while match := _RUN.fullmatch(line):
        name = match[1].decode("ascii")
        if name in result:
            raise ValueError(f"duplicate harness: {name}")
        result[name] = _parse_harness(lines, expected[name], None if skipped is None else skipped.setdefault(name, []))
        line = _nonblank(lines)
        if result[name] and line == _RERUN + _TARGETS[name]:
            line = _nonblank(lines)
            require_trailer |= bool(_RUN.fullmatch(line))
    if result.keys() != _TARGETS.keys():
        raise ValueError("missing or unknown harness")
    failed_targets = [_TARGETS[name] for name, ids in result.items() if ids]
    _check_trailer(line, lines, failed_targets, required=require_trailer)
    return result
