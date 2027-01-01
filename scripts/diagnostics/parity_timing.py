"""Passive observations of serial pretty output, never a test verdict."""

import json
import os
from pathlib import Path
import re
import subprocess
from time import monotonic_ns
from typing import TextIO


_CHUNK = 64 * 1024
_MAX_LINE = 16 * 1024
_HARNESS = re.compile(r" *Running (unittests src/main\.rs|tests/egui_reference_delete\.rs) \(.+\)")
_COUNT = re.compile(r"running ([0-9]{1,9}) tests?")
_TEST = re.compile(r"test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored(?:, .+)?)?")
_SUMMARY = re.compile(
    r"test result: (?:ok|FAILED)\. [0-9]+ passed; ([0-9]{1,9}) failed; "
    r"[0-9]+ ignored; [0-9]+ measured; [0-9]+ filtered out;(?: finished in [0-9.]+s)? ?"
)


class _Observer:
    def __init__(self, output: TextIO):
        self.output = output
        self.line: bytes | None = b""
        self.prefix_at: int | None = None
        self.harness: str | None = None
        self.remaining: int | None = None
        self.failed = 0
        self.footer_ids: int | None = None

    def feed(self, chunk: bytes, now: int) -> None:
        *lines, tail = chunk.split(b"\n")
        for fragment in lines:
            self._append(fragment)
            if self.line is not None:
                self._complete(self.line.removesuffix(b"\r").decode("utf-8", errors="replace"), now)
            self.line, self.prefix_at = b"", None
        self._append(tail)
        if self.remaining and self.prefix_at is None and self.line:
            row = _TEST.fullmatch(self.line.decode("utf-8", errors="replace"))
            if row and row[2] is None and _valid_id(row[1]):
                self.prefix_at = now

    def _append(self, fragment: bytes) -> None:
        # 長大な診断行は観測対象外にし、raw保存には影響させない。
        if self.line is not None:
            self.line = self.line + fragment if len(self.line) + len(fragment) <= _MAX_LINE else None

    def _complete(self, line: str, now: int) -> None:
        if self.harness is None:
            if match := _HARNESS.fullmatch(line):
                self.harness = match[1]
                self.remaining, self.failed, self.footer_ids = None, 0, None
        elif self.remaining is None:
            if match := _COUNT.fullmatch(line):
                self.remaining = int(match[1])
        elif self.remaining:
            if line == "failures:":
                self.remaining = 0
                self._footer(line)
            elif (row := _TEST.fullmatch(line)) and row[2] and _valid_id(row[1]):
                self._record(row[1], row[2].split(",", 1)[0], now)
                self.remaining -= 1
        else:
            self._footer(line)

    def _footer(self, line: str) -> None:
        # 捕捉された失敗出力を次のハーネスとして読まない。
        if line == "failures:":
            self.footer_ids = 0
        elif self.footer_ids is not None and line.startswith("    ") and _valid_id(line[4:]):
            self.footer_ids += 1
        elif (summary := _SUMMARY.fullmatch(line)) and int(summary[1]) == self.failed and (
            not self.failed or self.failed == self.footer_ids
        ):
            self.harness = None
        elif line:
            self.footer_ids = None

    def _record(self, test_id: str, result: str, now: int) -> None:
        self.failed += result == "FAILED"
        elapsed = None
        if self.prefix_at is not None and self.prefix_at < now:
            elapsed = (now - self.prefix_at) / 1_000_000_000
        self.output.write(json.dumps({"harness": self.harness, "test_id": test_id,
                                      "result": result, "observed_seconds": elapsed}) + "\n")


def _valid_id(value: str) -> bool:
    return all(part.isidentifier() for part in value.split("::"))


def capture_timed(root: Path, lease: int, command: list[str], output: Path, timings: Path) -> int:
    """Save merged child bytes and optional timing observations to new files.

    Run in root with the existing lease FD inherited. Observed seconds are the
    gap between reads of a bare pretty prefix and a newline-terminated result,
    not exact test duration. Coalesced or ambiguous observations are null.
    """
    with output.open("xb") as raw, timings.open("x", encoding="utf-8", newline="\n") as records:
        observer = _Observer(records)
        with subprocess.Popen(command, cwd=root, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                              pass_fds=(lease,)) as child:
            assert child.stdout is not None
            while chunk := os.read(child.stdout.fileno(), _CHUNK):
                now = monotonic_ns()
                raw.write(chunk)
                raw.flush()
                observer.feed(chunk, now)
                records.flush()
            return child.wait()
