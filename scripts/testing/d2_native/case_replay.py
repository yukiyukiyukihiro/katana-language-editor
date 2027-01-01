"""Native target kind/source header AND exact fixed target/ID success."""

import re
from pathlib import PurePosixPath

from .contract import require
from .native_cases import CASES
from .output import RUN, SUMMARY, blocks, passed


def headers(raw):
    for line in raw.decode("utf-8", errors="strict").splitlines():
        match = RUN.fullmatch(line)
        if not match:
            continue
        path = match[1].replace("\\", "/")
        name = PurePosixPath(path).name
        for case in CASES:
            if re.sub(r"-[a-f0-9]{16}(?:\.exe)?$", "", name) != case["target"]:
                continue
            source = case["source"]
            descriptor = ("unittests " if case["kind"] == "bin" else "") + source
            expected = rf"\s*Running {re.escape(descriptor)} \((?:.*/)?(?:debug|release)/deps/{case['target']}-[a-f0-9]{{16}}(?:\.exe)?\)\s*"
            require(re.fullmatch(expected, line.replace("\\", "/")), "native target kind/path collision")


def exact(raw, code, case, inventory):
    headers(raw)
    rows = set(inventory)
    target_rows = {row for row in rows if row[0] == case["target"]}
    require(len(target_rows) == len(rows) and (case["target"], case["test_id"]) in target_rows,
            "native target inventory missing or ambiguous")
    result = passed(raw, code, {(case["target"], case["test_id"])}, exact_native=True)
    native_blocks = [(target, lines) for target, lines in blocks(raw, code) if target == case["target"]]
    require(len(native_blocks) == 1, "native target output missing or duplicated")
    summaries = [SUMMARY.fullmatch(line) for line in native_blocks[0][1] if line.startswith("test result:")]
    require(len(summaries) == 1 and summaries[0] is not None and
            int(summaries[0][5]) == len(target_rows) - 1,
            "native filtered count differs from target inventory")
    return result


def case_for_label(label):
    return next((case for case in CASES if case["label"] == label), None)
