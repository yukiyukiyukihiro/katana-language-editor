"""Observe process-name snapshots, not all Rust processes or descendants.

POSIX scopes are limited to 15 UTF-8 bytes for portability; this is not a claim
that every operating system exposes complete basenames with that exact limit.
"""

import argparse
import csv
import io
import json
import os
import platform
import subprocess
import sys
from datetime import datetime, timezone


def parse_posix_output(output):
    """Parse `ps -axo pid=,ucomm=` output without consulting command arguments."""
    rows = []
    for line in output.splitlines():
        fields = line.split(None, 1)
        if len(fields) != 2 or not fields[0].isdigit() or not fields[1].strip():
            raise ValueError("invalid ps row")
        rows.append({"pid": int(fields[0]), "name": fields[1].strip()})
    _validate_rows(rows)
    return rows


def parse_windows_output(output):
    """Parse the five locale-independent tasklist CSV fields emitted with /NH."""
    reader = csv.reader(io.StringIO(output, newline=""), strict=True)
    rows = []
    for fields in reader:
        if len(fields) != 5:
            raise ValueError("invalid tasklist row")
        name, pid_text = fields[0].strip(), fields[1].strip()
        if not name or not pid_text.isdigit():
            raise ValueError("invalid tasklist row")
        rows.append({"pid": int(pid_text), "name": name})
    _validate_rows(rows)
    return rows


def _validate_rows(rows):
    pids = [row["pid"] for row in rows]
    if any(pid < 0 for pid in pids) or len(pids) != len(set(pids)):
        raise ValueError("invalid or duplicate process PID")
    if not rows:
        raise ValueError("empty process snapshot")


def collect_processes():
    """Collect a live snapshot; scope length is portability-limited on POSIX."""
    if os.name == "nt" and sys.platform == "win32":
        result = subprocess.run(["tasklist", "/FO", "CSV", "/NH"],
                                check=True, capture_output=True, text=True)
        rows = parse_windows_output(result.stdout)
    elif os.name == "posix" and sys.platform in ("darwin", "linux"):
        result = subprocess.run(["ps", "-axo", "pid=,ucomm="],
                                check=True, capture_output=True, text=True)
        rows = parse_posix_output(result.stdout)
    else:
        raise RuntimeError("unsupported operating system")
    if os.getpid() not in {row["pid"] for row in rows}:
        raise ValueError("current Python PID missing from process snapshot")
    return rows


def _comparison_name(name, windows):
    value = name.casefold() if windows else name
    return value[:-4] if windows and value.endswith(".exe") else value


def filter_processes(rows, exact, prefixes, windows):
    exact_names = {_comparison_name(name, windows) for name in exact}
    prefix_names = tuple(_comparison_name(name, windows) for name in prefixes)
    return [row for row in rows
            if _comparison_name(row["name"], windows) in exact_names
            or any(_comparison_name(row["name"], windows).startswith(prefix)
                   for prefix in prefix_names)]


def validate_scope(exact, prefixes, windows):
    if not exact and not prefixes:
        raise ValueError("at least one --exact or --prefix scope is required")
    for name in (*exact, *prefixes):
        if not name or not name.strip() or name != name.strip() or "/" in name or "\\" in name:
            raise ValueError("scope must be a non-empty process name, not a path")
        if not windows and len(name.encode("utf-8")) > 15:
            raise ValueError("POSIX scope must be at most 15 UTF-8 bytes for portability")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exact", action="append", default=[])
    parser.add_argument("--prefix", action="append", default=[])
    parser.add_argument("--require-empty", action="store_true")
    args = parser.parse_args(argv)
    try:
        windows = os.name == "nt" and sys.platform == "win32"
        if not windows and not (os.name == "posix" and sys.platform in ("darwin", "linux")):
            raise RuntimeError("unsupported operating system")
        validate_scope(args.exact, args.prefix, windows)
        rows = collect_processes()
        matched = filter_processes(rows, args.exact, args.prefix, windows)
        record = {
            "observed_at": datetime.now(timezone.utc).isoformat(),
            "platform": platform.system(),
            "scope": {"exact": args.exact, "prefix": args.prefix},
            "filtered_rows": matched,
            "observation": ("process-name snapshot only; not proof of complete Rust process "
                            "absence or descendant absence; POSIX scopes are limited to 15 UTF-8 bytes for portability"),
        }
        print(json.dumps(record, sort_keys=True))
        return 1 if args.require_empty and matched else 0
    except (OSError, subprocess.SubprocessError, ValueError, RuntimeError, csv.Error) as error:
        print(json.dumps({"error": str(error), "platform": platform.system()},
                         sort_keys=True), file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
