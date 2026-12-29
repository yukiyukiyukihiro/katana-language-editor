"""CLI boundary for Storybook artifact cleanup."""

import argparse
from pathlib import Path
import json
import time

if __package__:
    from .cleanup_storybook_test_artifacts_impl import CACHE, MAX_AGE_DAYS, REPO, clean, journal_writer
else:
    from cleanup_storybook_test_artifacts_impl import CACHE, MAX_AGE_DAYS, REPO, clean, journal_writer


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--report", type=Path, required=True)
    parser.add_argument("--keep-name", action="append", default=[])
    args = parser.parse_args()
    if any(Path(name).name != name or name in (".", "..") for name in args.keep_name):
        parser.error("keep-name requires a directory basename")
    report_path = args.report.resolve()
    if not report_path.is_relative_to((REPO / "tmp/acceptance").resolve()):
        parser.error("report must be inside this repository's tmp/acceptance")
    report_path.parent.mkdir(parents=True, exist_ok=True)
    with report_path.open("x", encoding="utf-8") as output, \
            report_path.with_suffix(".events.jsonl").open("x", encoding="utf-8") as journal:
        try:
            cutoff = time.time_ns() - MAX_AGE_DAYS * 24 * 60 * 60 * 1_000_000_000
            report = clean(CACHE, cutoff, args.apply, journal_writer(journal), args.keep_name)
        except (OSError, ValueError) as error:
            report = {"error": str(error), "candidates": [], "removed": [], "skipped": []}
        json.dump(report, output, ensure_ascii=False, indent=2)
        output.write("\n")
    print(json.dumps({"report": str(report_path), "eligible": len(report["candidates"]),
                      "allocated_bytes": sum(c["allocated_bytes"] for c in report["candidates"]),
                      "removed": len(report["removed"]), "skipped": len(report["skipped"]),
                      "error": report["error"]}))
    return 1 if report["error"] is not None else 0


if __name__ == "__main__":
    raise SystemExit(main())
