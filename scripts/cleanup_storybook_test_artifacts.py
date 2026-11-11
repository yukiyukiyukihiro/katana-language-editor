"""既知の古いStorybook検査生成物だけを整理する。Cargo targetは扱わない。"""

import argparse
from dataclasses import asdict, dataclass
import json
import os
from pathlib import Path
import re
import shutil
import stat
import time
import uuid

REPO = Path(__file__).resolve().parents[1]
CACHE = REPO / "tools/kle-storybook/target/storybook-contract-tests"
MAX_AGE_DAYS = 7
BLOCK_BYTES = 512
MAX_PID = (1 << 31) - 1
PATTERN = re.compile(
    r"(?:contract-check|interaction-roundtrip|navigation-input|motion-plan)"
    r"-(?P<pid>[1-9][0-9]*)-(?:[0-9]+-)?[0-9]+"
)


@dataclass(frozen=True)
class Candidate:
    path: str
    device: int
    inode: int
    newest_ns: int
    allocated_bytes: int


def validate_root(root):
    for path in (root, *root.parents):
        if path.is_symlink():
            raise ValueError(f"symlink ancestor rejected: {path}")
    if not root.is_dir():
        raise ValueError(f"artifact cache directory required: {root}")
    if not shutil.rmtree.avoids_symlink_attacks:
        raise ValueError("safe descriptor-based cleanup is unavailable")
    info = root.stat()
    return info.st_dev, info.st_ino


def pid_alive(pid):
    if not 0 < pid <= MAX_PID:
        raise ValueError("invalid producer pid")
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        return True
    return True


def tree_stats(path):
    initial = path.lstat()
    if not stat.S_ISDIR(initial.st_mode):
        raise ValueError(f"physical generated directory required: {path}")
    newest, allocated = initial.st_mtime_ns, initial.st_blocks * BLOCK_BYTES
    for parent, directories, files in os.walk(path, followlinks=False):
        for name in directories + files:
            child = Path(parent) / name
            info = child.lstat()
            if not (stat.S_ISREG(info.st_mode) or stat.S_ISDIR(info.st_mode)):
                raise ValueError(f"non-generated filesystem entry rejected: {child}")
            newest = max(newest, info.st_mtime_ns)
            allocated += info.st_blocks * BLOCK_BYTES
    return initial, newest, allocated


def inspect(path, cutoff_ns):
    match = PATTERN.fullmatch(path.name)
    if match is None:
        return None, "unknown-name"
    if path.is_symlink() or not path.is_dir():
        raise ValueError(f"physical generated directory required: {path}")
    pid = match.group("pid")
    if pid is not None and pid_alive(int(pid)):
        return None, "live-pid"
    info, newest, allocated = tree_stats(path)
    if newest >= cutoff_ns:
        return None, "recent-content"
    return Candidate(str(path), info.st_dev, info.st_ino, newest, allocated), None


def clean(root, cutoff_ns, apply=False, record_event=None, keep_names=()):
    if apply and record_event is None:
        raise ValueError("apply requires an event journal")
    identity = validate_root(root)
    candidates, skipped = [], []
    for path in sorted(root.iterdir()):
        if path.name in keep_names:
            skipped.append({"path": str(path), "reason": "explicit-preserve"})
            continue
        candidate, reason = inspect(path, cutoff_ns)
        if candidate is None:
            skipped.append({"path": str(path), "reason": reason})
        else:
            candidates.append(candidate)
    report = {"root": str(root), "apply": apply, "candidates": [asdict(c) for c in candidates],
              "skipped": skipped, "attempted": [], "removed": [], "partial_possible": [],
              "error": None}
    if apply:
        remove_candidates(root, identity, cutoff_ns, candidates, report, record_event)
    return report


def remove_candidates(root, identity, cutoff_ns, candidates, report, record_event):
    descriptor = os.open(root, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        info = os.fstat(descriptor)
        if (info.st_dev, info.st_ino) != identity:
            raise ValueError("cache identity changed")
        for candidate in candidates:
            report["attempted"].append(candidate.path)
            try:
                remove_one(root, descriptor, identity, cutoff_ns, candidate, record_event)
                report["removed"].append(candidate.path)
            except (OSError, ValueError) as error:
                report["error"] = str(error)
                report["partial_possible"].append(candidate.path)
                break
    finally:
        os.close(descriptor)


def remove_one(root, descriptor, identity, cutoff_ns, candidate, record_event):
    if validate_root(root) != identity:
        raise ValueError("cache identity changed")
    current, reason = inspect(Path(candidate.path), cutoff_ns)
    if current != candidate:
        raise ValueError(f"generated directory changed ({reason or 'metadata-changed'}): {candidate.path}")
    name = Path(candidate.path).name
    info = os.stat(name, dir_fd=descriptor, follow_symlinks=False)
    if (info.st_dev, info.st_ino) != (candidate.device, candidate.inode):
        raise ValueError(f"generated directory replaced: {name}")
    pin = os.open(name, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=descriptor)
    quarantine = f".kle-cleanup-{uuid.uuid4()}"
    event = {"original": candidate.path, "quarantine": str(root / quarantine)}
    try:
        pinned = os.fstat(pin)
        if (pinned.st_dev, pinned.st_ino) != (candidate.device, candidate.inode):
            raise ValueError("generated directory changed before quarantine")
        record_event({**event, "stage": "rename-intent"})
        os.rename(name, quarantine, src_dir_fd=descriptor, dst_dir_fd=descriptor)
        finish_quarantined(root, descriptor, name, quarantine, candidate, event, record_event)
    finally:
        os.close(pin)


def finish_quarantined(root, descriptor, name, quarantine, candidate, event, record_event):
    record_event({**event, "stage": "quarantined"})
    try:
        info, newest, allocated = tree_stats(root / quarantine)
        observed = (info.st_dev, info.st_ino, newest, allocated)
        expected = (candidate.device, candidate.inode, candidate.newest_ns, candidate.allocated_bytes)
        if observed != expected:
            raise ValueError("quarantined directory changed; deletion refused")
    except (OSError, ValueError):
        record_event({**event, "stage": "quarantine-kept-validation-failed"})
        raise
    record_event({**event, "stage": "delete-intent", "partial_removal_possible": True})
    shutil.rmtree(quarantine, dir_fd=descriptor)
    record_event({**event, "stage": "deleted"})


def journal_writer(stream):
    def record(event):
        stream.write(json.dumps(event) + "\n")
        stream.flush()
        os.fsync(stream.fileno())
    return record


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
