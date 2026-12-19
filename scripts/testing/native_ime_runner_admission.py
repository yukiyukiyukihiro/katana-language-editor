"""Read-only admission report for the KLE native IME runner pool."""

import argparse
import json
import subprocess
import sys

from d2_native.contract import require
from d2_native.github_io import API, api


PLATFORMS = ("macos", "windows", "linux")
OS_LABELS = frozenset(PLATFORMS)
KLE_LABEL = "kle-native-ime"
MAX_API_BYTES = 1024 * 1024


def _labels(runner):
    labels = runner.get("labels")
    require(type(labels) is list, "runner labels must be a list")
    result = {}
    for label in labels:
        require(type(label) is dict and {"name", "type"} <= set(label), "invalid runner label")
        require(type(label["name"]) is str and label["name"], "invalid runner label name")
        require(type(label["type"]) is str and label["type"] in {"read-only", "custom"},
                "invalid runner label type")
        folded = label["name"].casefold()
        require(folded not in result, "duplicate runner label")
        result[folded] = label["type"]
    return result


def _runner(runner, ids):
    required = {"id", "os", "status", "busy", "labels"}
    require(type(runner) is dict and required <= set(runner), "malformed runner")
    runner_id = runner["id"]
    require(type(runner_id) is int and runner_id > 0, "invalid runner id")
    require(runner_id not in ids, "duplicate runner id")
    ids.add(runner_id)
    require(type(runner["os"]) is str and runner["os"], "invalid runner OS")
    require(type(runner["status"]) is str and runner["status"] in {"online", "offline"},
            "invalid runner status")
    require(type(runner["busy"]) is bool, "invalid runner busy flag")
    return runner_id, runner["os"].casefold(), runner["status"], runner["busy"], _labels(runner)


def _tagged_platform(os_name, labels):
    if KLE_LABEL not in labels:
        return None
    require(labels[KLE_LABEL] == "custom", "KLE label must be custom")
    require("katana-native-e2e" not in labels, "mixed KLE task labels are forbidden")
    require(os_name in OS_LABELS, "unknown OS on tagged runner")
    require(labels.get("self-hosted") == "read-only", "missing self-hosted label")
    require(labels.get(os_name) == "read-only", "missing matching OS label")
    require(not {name for name, kind in labels.items() if kind == "custom"} - {KLE_LABEL},
            "unexpected custom task label")
    require(not (OS_LABELS - {os_name}) & labels.keys(), "conflicting OS labels")
    return os_name


def admission(pages):
    """Validate GitHub runner pages and return a JSON-able readiness report."""
    require(type(pages) is list and pages, "runner pages must be a non-empty list")
    total = None
    ids = set()
    report = {platform: {state: [] for state in ("ready", "busy", "offline")}
              for platform in PLATFORMS}
    registered = 0
    for page in pages:
        require(type(page) is dict and type(page.get("total_count")) is int,
                "malformed runner page")
        require(page["total_count"] >= 0, "invalid runner total")
        total = page["total_count"] if total is None else total
        require(page["total_count"] == total, "runner totals differ between pages")
        runners = page.get("runners")
        require(type(runners) is list, "runner page items must be a list")
        registered += len(runners)
        for runner in runners:
            runner_id, os_name, status, busy, labels = _runner(runner, ids)
            platform = _tagged_platform(os_name, labels)
            if platform is None:
                continue
            state = "offline" if status == "offline" else ("busy" if busy else "ready")
            report[platform][state].append(runner_id)
    require(total == registered, "runner total does not match pages")
    return {"registered": total, "platforms": report}


def _has_all_platforms(report):
    return all(report["platforms"][platform]["ready"] for platform in PLATFORMS)


def main():
    parser = argparse.ArgumentParser(description="inspect native IME runner readiness")
    parser.parse_args()
    try:
        pages = api(f"{API}/runners?per_page=100", pages=True, max_bytes=MAX_API_BYTES)
        report = admission(pages)
    except (OSError, subprocess.SubprocessError, ValueError) as error:
        print(f"native IME runner admission failed: {error}", file=sys.stderr)
        return 2
    print(json.dumps(report, sort_keys=True))
    return 0 if _has_all_platforms(report) else 1


if __name__ == "__main__":
    raise SystemExit(main())
