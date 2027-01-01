"""Require source-bound exact replays before the expensive local parity suite."""

import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time
from uuid import uuid4

from parity_run_state import digest, exclusive, source_identity, write_json
from parity_test_log import ignored_replays, interrupted_test, observed_failures, parse_full, parse_listing
from parity_timing import capture_timed


ROOT = Path(__file__).resolve().parents[2]
STATE = ROOT / "tmp/verification/parity"
CARGO = ["cargo", "test", "--locked", "--color", "never", "--no-fail-fast", "-p", "katana-parity-check", "--all-features"]
HARNESSES = {
    ("bin", "katana-parity-check"): "unittests src/main.rs",
    ("test", "egui_reference_delete"): "tests/egui_reference_delete.rs",
}
CASE = r"[A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*)*"
RUNNING = re.compile(r"\s*Running (.+?) \((.+)\)")


def legacy_failures(directory: Path) -> dict[str, list[str]]:
    registration = directory / "legacy.json"
    if not registration.exists():
        return {}
    legacy = json.loads(registration.read_text(encoding="utf-8"))
    output = Path(legacy["output"])
    receipt = output / "exits.tsv"
    if not receipt.is_file():
        raise ValueError(f"previous suite is not yet collected: {output}")
    exits = dict(line.split("\t") for line in receipt.read_text(encoding="utf-8").splitlines())
    status = exits.get("full_pc")
    if (status is None or not status.isdecimal() or exits.get("source_unchanged") != "0"
            or exits.get("batch_exit") != ("0" if status == "0" else "1")
            or (output / "source-before.json").read_bytes() != (output / "source-after.json").read_bytes()):
        raise ValueError(f"previous suite has no complete, source-bound receipt: {output}")
    listing = Path(legacy["listing"])
    if digest(listing) != legacy["listing_sha256"]:
        raise ValueError("previous compiler listing changed after registration")
    expected = combined_listing(listing.read_bytes())
    failures = parse_full((output / "full_pc.log").read_bytes(), expected)
    if (status == "0") != (not any(failures.values())):
        raise ValueError("previous suite exit code disagrees with test results")
    return {harness: names for harness, names in failures.items() if names}


def combined_listing(raw: bytes) -> dict[str, set[str]]:
    results = {}
    harness = None
    lines = []
    for line in raw.splitlines(keepends=True):
        match = RUNNING.fullmatch(line.decode("utf-8").rstrip("\r\n"))
        if not match:
            if harness is not None:
                lines.append(line)
            continue
        if harness is not None:
            results[harness] = parse_listing(b"".join(lines))
        harness, _ = match.groups()
        if harness in results or harness not in HARNESSES.values():
            raise ValueError("duplicate or unknown legacy test harness")
        lines = []
    if harness is not None:
        results[harness] = parse_listing(b"".join(lines))
    if set(results) != set(HARNESSES.values()) or not all(results.values()):
        raise ValueError("incomplete legacy listing")
    return results


def load_previous(directory: Path) -> dict[str, list[str]]:
    state = directory / "latest.json"
    if not state.exists():
        return legacy_failures(directory)
    previous = json.loads(state.read_text(encoding="utf-8"))
    run = previous["run"]
    if not re.fullmatch(r"[0-9a-f]{32}", run):
        raise ValueError("invalid previous run identity")
    known = previous["known_failures"]
    if not isinstance(known, dict):
        raise ValueError("invalid previous failed test catalog")
    for harness, names in known.items():
        if harness not in HARNESSES.values() or not isinstance(names, list) or not all(
            isinstance(name, str) and re.fullmatch(CASE, name) for name in names
        ):
            raise ValueError("invalid previous failed test identities")
    prior_log = directory / run / "full.log"
    if previous["phase"] in {"full", "incomplete"} and not prior_log.is_file():
        raise ValueError(f"uncollected full suite has no raw log: {prior_log}")
    if prior_log.is_file():
        raw = prior_log.read_bytes()
        observed = observed_failures(raw)
        if (previous["phase"] == "incomplete" and previous.get("reason") == "missing test results"
                and type(previous.get("full_exit_code")) is int and previous["full_exit_code"] == 0):
            # 完走した未実行行は次回の必須再試験にのみ使い、前回の不合格を変更しない。
            inputs = json.loads((prior_log.parent / "inputs.json").read_bytes())
            lists = {name: parse_listing((prior_log.parent / f"listing-{index}.log").read_bytes())
                     for index, name in enumerate(sorted(HARNESSES.values()))}
            if (inputs["tests"] != {name: sorted(ids) for name, ids in lists.items()}
                    or set(inputs["binaries"]) != lists.keys() or not all(lists.values())
                    or inputs["source"] != json.loads((prior_log.parent / "source.json").read_bytes())):
                raise ValueError("prior replay inputs disagree with recorded listings or source")
            observed = ignored_replays(raw, lists)
        elif previous["phase"] in {"full", "incomplete"}:
            harness, name = interrupted_test(raw)
            observed.setdefault(harness, []).append(name)
        for harness, names in observed.items():
            known[harness] = sorted(set(known.get(harness, [])) | set(names))
    return known


def capture(root: Path, lease: int, command: list[str], output: Path) -> int:
    with output.open("xb") as stream:
        return subprocess.run(command, cwd=root, stdout=stream, stderr=subprocess.STDOUT,
                              pass_fds=(lease,), check=False).returncode


def build_paths(log: Path, target: Path) -> dict[str, Path]:
    paths = {}
    for line in log.read_text(encoding="utf-8").splitlines():
        if not line.startswith("{"):
            continue
        item = json.loads(line)
        if item.get("reason") != "compiler-artifact" or not item.get("executable"):
            continue
        info = item["target"]
        kinds = info["kind"]
        harness = HARNESSES.get((kinds[0], info["name"])) if len(kinds) == 1 else None
        if harness is None or not item["profile"]["test"]:
            continue
        binary = Path(item["executable"]).resolve(strict=True)
        if harness in paths or not binary.is_file() or not binary.is_relative_to(target):
            raise ValueError(f"ambiguous or non-private test executable: {harness}")
        paths[harness] = binary
    if set(paths) != set(HARNESSES.values()):
        raise ValueError("Cargo did not identify both test executables")
    return paths


def valid_exact(raw: bytes, name: str, population: int, exit_code: int) -> bool:
    lines = raw.decode("utf-8").splitlines()
    executed = [line for line in lines if line.startswith("test ") and not line.startswith("test result:")]
    summaries = [line for line in lines if line.startswith("test result:")]
    expected = f"test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; {population - 1} filtered out;"
    return (exit_code == 0 and lines.count("running 1 test") == 1
            and executed == [f"test {name} ... ok"] and len(summaries) == 1
            and summaries[0].startswith(expected))


def identities(paths: dict[str, Path]) -> dict[str, str]:
    return {harness: digest(path) for harness, path in paths.items()}


def require_running(raw: bytes, root: Path, paths: dict[str, Path]) -> None:
    actual = {}
    for line in raw.decode("utf-8").splitlines():
        match = RUNNING.fullmatch(line)
        if not match:
            continue
        harness, file = match.groups()
        if harness in actual:
            raise ValueError(f"test executable started twice: {harness}")
        actual[harness] = (root / file).resolve()
    if actual != paths:
        raise ValueError("Cargo did not run the certified test executables")
