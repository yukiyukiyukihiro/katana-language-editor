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
MERGED = re.compile(r"all doctests ran in \d+(?:\.\d+)?s; merged doctests compilation took \d+(?:\.\d+)?s")


def canonical_id(target, name):
    if target.startswith("doc:"):
        return re.sub(r" - (?:compile(?: fail)?|should panic)$", "", name)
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


def merged_suites(lines, listing):
    # rustdoc の結合実行と個別実行は別集計。片側の過不足を合計で相殺させない。
    end = COUNT if listing else SUMMARY
    item = LIST if listing else TEST
    suites, pending = [], []
    for line in lines:
        summary = end.fullmatch(line)
        if summary:
            require(pending and len(suites) < 2, "empty or extra doctest summary")
            if not listing:
                count = len(pending) - 1
                label = "test" if count == 1 else "tests"
                require(count > 0 and pending[0] == f"running {count} {label}", "doctest run count mismatch")
                require(int(summary[5]) == 0, "filtered doctest run")
            suites.append(pending + [line])
            pending = []
        else:
            header = not listing and not pending and re.fullmatch(r"running \d+ tests?", line)
            require(header or item.fullmatch(line), "malformed merged doctest output")
            pending.append(line)
    require(suites and not pending, "missing doctest summary")
    return suites


def untimed_doc_listing(lines, content):
    # rustdoc 1.99.1 の --list は時間行なしでも、各集計直前に空行を出す。
    groups = merged_suites(content, listing=True)
    require(len(groups) == 2, "expected two untimed doctest sections")
    pretty = []
    for group in groups:
        for entry in group[:-1]:
            require(re.fullmatch(r".+\.rs - (?:.+ )?\(line [1-9][0-9]*\): test", entry),
                    "invalid untimed doctest source location")
        pretty.extend([*group[:-1], "", group[-1]])
    require(pretty == lines, "invalid untimed doctest list layout")
    return groups


def suites(raw, exit_code, *, listing):
    for target, lines in blocks(raw, exit_code):
        if not target.startswith("doc:"):
            yield target, lines
            continue
        content = [line for line in lines if line]
        if any(line.startswith("all doctests ran") for line in content):
            require(MERGED.fullmatch(content[-1]), "invalid merged doctest footer")
            groups = merged_suites(content[:-1], listing)
        elif listing and sum(1 for line in content if COUNT.fullmatch(line)) > 1:
            groups = untimed_doc_listing(lines, content)
        else:
            groups = [lines]
        for group in groups:
            yield target, group


def inventory(raw, exit_code):
    result = []
    for target, lines in suites(raw, exit_code, listing=True):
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
    require(result and len(result) == len(set(result)), "zero inventory or duplicate test across suites")
    return result


def passed(raw, exit_code, expected, *, exact_native=False):
    actual, summaries = [], []
    for target, lines in suites(raw, exit_code, listing=False):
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
