"""Stable, colorless Cargo/libtest output, not RTK summaries or Cargo JSON."""

import re
from pathlib import PurePosixPath

from .contract import require

RUN = re.compile(r"^\s*Running .+ \((.+)\)\s*$")
DOC = re.compile(r"^\s*Doc-tests (\S+)\s*$")
SUMMARY = re.compile(
    r"^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; "
    r"(\d+) filtered out; finished in .+$")
TEST = re.compile(r"^test (.+) \.\.\. (ok|FAILED|ignored(?:, .*)?)$")
LIST = re.compile(r"^(.+): (test|benchmark)$")
COUNT = re.compile(r"^(\d+) tests?, (\d+) benchmarks?$")


def canonical_id(target, name):
    if target.startswith("doc:"):
        return re.sub(r" - (?:compile fail|should panic)$", "", name)
    return name


def failed_process_message(raw, exit_code):
    message = f"actual process failed (exit {exit_code})"
    failures = []
    for line in raw.decode("utf-8", errors="replace").splitlines():
        match = TEST.fullmatch(line)
        if match and match[2] == "FAILED":
            failures.append(ascii(match[1][:160]))
            if len(failures) == 16:
                break
    if failures:
        message += "; failed tests: " + ", ".join(failures)
    return message


def blocks(raw, exit_code):
    require(type(exit_code) is int, "actual process failed")
    if exit_code != 0:
        raise ValueError(failed_process_message(raw, exit_code))
    text = raw.decode("utf-8", errors="strict")
    require("\x1b" not in text and "\r" not in text, "non-canonical colored/progress output")
    result, seen, current = [], set(), None
    for line in text.splitlines():
        run, doc = RUN.fullmatch(line), DOC.fullmatch(line)
        if run or doc:
            if run:
                filename = PurePosixPath(run[1].replace("\\", "/")).name
                target = re.sub(r"-[a-f0-9]{16}(?:\.exe)?$", "", filename)
            else:
                target = "doc:" + doc[1]
            require(target not in seen, "duplicate Cargo target block")
            seen.add(target)
            current = []
            result.append((target, current))
        elif current is not None:
            current.append(line)
    require(result, "no raw Cargo target output")
    return result


def inventory(raw, exit_code):
    result = []
    for target, lines in blocks(raw, exit_code):
        ids, counts = [], []
        for line in lines:
            item, count = LIST.fullmatch(line), COUNT.fullmatch(line)
            if item:
                require(item[2] == "test", "benchmark inventory needs explicit contract")
                ids.append(canonical_id(target, item[1]))
            if count:
                counts.append((int(count[1]), int(count[2])))
        require(len(ids) == len(set(ids)), "duplicate test in target")
        require(counts == [(len(ids), 0)], "missing/duplicate/mismatched list summary")
        result.extend((target, name) for name in ids)
    require(result, "zero inventory")
    return result


def passed(raw, exit_code, expected, *, exact_native=False):
    actual, summaries = [], []
    for target, lines in blocks(raw, exit_code):
        ids, summary = [], []
        for line in lines:
            item, result = TEST.fullmatch(line), SUMMARY.fullmatch(line)
            if item:
                require(item[2] == "ok", "failed or ignored test")
                ids.append((target, canonical_id(target, item[1])))
            if result:
                summary.append(tuple(int(result[i]) for i in range(1, 6)))
            elif line.startswith("test result:"):
                raise ValueError("non-success/malformed libtest summary")
            elif line.startswith("test ") and not item:
                raise ValueError("unknown libtest result line")
        require(len(summary) == 1, "missing/duplicate summary")
        count, failed, ignored, measured, filtered = summary[0]
        require((count, failed, ignored, measured) == (len(ids), 0, 0, 0),
                "summary differs from successful lines")
        actual.extend(ids)
        summaries.append(summary[0])
    require(actual and len(actual) == len(set(actual)), "zero match or duplicate ok")
    require(set(actual) == set(expected), "executed IDs differ from expected runtime inventory")
    if exact_native:
        require(len(actual) == len(summaries) == 1 and summaries[0][:4] == (1, 0, 0, 0),
                "native must pass exactly once")
    return set(actual)
