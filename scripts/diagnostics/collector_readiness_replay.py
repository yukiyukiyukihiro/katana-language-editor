"""Replay the six known collector readiness failures without release authority."""

import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys

from parity_run_state import write_json


ROOT = Path(__file__).resolve().parents[2]
PREFIX = "test_runner_platform_collection_readiness.CollectionReadinessTests."
CASES = tuple(PREFIX + name for name in (
    "test_fragmented_frame_reassembles_with_original_deadline",
    "test_partial_frame_eof_is_failure_after_real_reap",
    "test_readiness_failure_keeps_exact_primary_evidence_notes",
    "test_silent_peer_exhausts_single_total_readiness_budget",
    "test_wrong_nonce_is_failure_after_real_reap",
    "test_wrong_pid_is_failure_after_real_reap",
))
RESULT = re.compile(r"[\w]+ \(([\w.]+)\) \.\.\. (ok|FAIL|ERROR|skipped.*)")
PIPES = ("stdin", "stdout", "stderr")


def admitted_source(root: Path) -> list[dict]:
    from runner_platform.collection_admission import admission

    return admission(root)


def complete_reap(process: dict) -> bool:
    return (process["complete"] is True
            and type(process["returncode"]) is int
            and process["returncode"] == process["repeated_wait"]
            and process["wait_errors"] == []
            and exact_flags(process["pipes_closed"], PIPES, True)
            and exact_flags(process["workers_alive"], (*PIPES, "wait"), False))


def exact_flags(values: object, keys: tuple[str, ...], flag: bool) -> bool:
    return isinstance(values, dict) and values.keys() == set(keys) and all(
        value is flag for value in values.values())


def read_case(path: Path) -> dict:
    records = list((path / "transport").glob("ownership-*.json"))
    if len(records) != 1:
        raise ValueError(f"expected one ownership record, got {len(records)}")
    record = json.loads(records[0].read_bytes())
    launch = record["launch"]
    if (launch["seconds"] != 0.5 or launch["deadline"] - launch["started"] != 0.5
            or record["deadline"] != launch["deadline"]):
        raise ValueError("record does not attest the unchanged 0.5s deadline")
    processes = record["processes"]
    if len(processes) != 1 or not complete_reap(processes[0]):
        raise ValueError("incomplete collector process recovery")
    return {"ownership": records[0].relative_to(path.parent).as_posix(),
            "import_marker_present": record["import_marker_present"],
            "reads": record["readiness"]["reads"], "error": record["readiness"]["error"]}


def inspect_run(raw: Path, log: str) -> tuple[dict, list[str]]:
    results = [match.groups() for line in log.splitlines() if (match := RESULT.fullmatch(line))]
    errors = [] if sorted(results) == sorted((case, "ok") for case in CASES) else [
        "test outcomes do not show exactly six passes"]
    if not raw.is_dir() or {entry.name for entry in raw.iterdir()} != set(CASES):
        errors.append("raw case set does not match the requested six")
    outcomes = {}
    for case in CASES:
        try:
            outcomes[case] = read_case(raw / case)
        except (KeyError, TypeError, ValueError, OSError) as error:
            errors.append(f"{case}: {error}")
    return outcomes, errors


def new_output(root: Path, requested: Path) -> Path:
    output = (root / requested).resolve()
    temporary = root / "tmp"
    if temporary.resolve() != temporary or output == temporary or not output.is_relative_to(temporary):
        raise ValueError("output must be a new directory inside repository tmp/")
    output.mkdir(parents=True, exist_ok=False)
    return output


def invoke(root: Path, output: Path) -> int:
    raw = output / "raw"
    environment = dict(os.environ, PYTHONDONTWRITEBYTECODE="1", KLE_COLLECTION_TEST_EVIDENCE=str(raw))
    with (output / "tests.log").open("xb") as log:
        return subprocess.run([sys.executable, "-B", "-m", "unittest", "-v", *CASES],
                              cwd=root, env=environment, stdout=log,
                              stderr=subprocess.STDOUT, check=False).returncode


def replay(root: Path, requested: Path) -> int:
    output = new_output(root, requested)
    before = admitted_source(root)
    write_json(output / "source-before.json", {"files": before})
    status = invoke(root, output)
    log = (output / "tests.log").read_text(encoding="utf-8", errors="replace")
    outcomes, errors = inspect_run(output / "raw", log)
    try:
        after = admitted_source(root)
        write_json(output / "source-after.json", {"files": after})
        if before != after:
            errors.append("admitted source changed during replay")
    except (ValueError, OSError, RuntimeError) as error:
        errors.append(f"source after replay: {error}")
    write_json(output / "diagnostic.json", {
        "schema": "kle.collector-readiness-diagnostic.v1", "diagnostic_only": True,
        "python": sys.version, "test_exit": status, "outcomes": outcomes, "errors": errors,
    })
    print(f"Collector readiness diagnostic: {output / 'diagnostic.json'}")
    return (128 - status if status < 0 else status) or int(bool(errors))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    return replay(ROOT, parser.parse_args().output)


if __name__ == "__main__":
    sys.exit(main())
