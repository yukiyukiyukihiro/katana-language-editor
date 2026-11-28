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
from parity_test_log import interrupted_test, observed_failures, parse_full, parse_listing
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
        if previous["phase"] in {"full", "incomplete"}:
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


class Run:
    def __init__(self, root: Path, directory: Path, lease: int):
        self.root = root
        self.directory = directory
        self.lease = lease
        self.known = load_previous(directory)
        self.output = directory / uuid4().hex
        self.output.mkdir()
        self.started = time.monotonic()

    def report(self, phase: str, **outcome) -> None:
        data = dict(run=self.output.name, phase=phase, known_failures=self.known,
                    elapsed_seconds=round(time.monotonic() - self.started, 3), **outcome)
        write_json(self.output / "state.json", data)
        write_json(self.directory / "latest.json", data)

    def replay(self, paths: dict[str, Path], listed: dict[str, set[str]], built: dict[str, str]) -> None:
        results = []
        for harness, names in self.known.items():
            if absent := sorted(set(names) - listed[harness]):
                raise ValueError(f"known failed test disappeared: {harness}::{absent[0]}")
        for harness, names in sorted(self.known.items()):
            for name in sorted(set(names)):
                path = self.output / f"replay-{len(results)}.log"
                started = time.monotonic()
                kind, binary = next(key for key, label in HARNESSES.items() if label == harness)
                command = CARGO + [f"--{kind}", binary, name, "--", "--exact", "--test-threads=1"]
                status = capture(self.root, self.lease, command, path)
                raw = path.read_bytes()
                passed = valid_exact(raw, name, len(listed[harness]), status)
                if passed:
                    require_running(raw, self.root, {harness: paths[harness]})
                    passed = digest(paths[harness]) == built[harness]
                results.append(dict(harness=harness, id=name, exit_code=status, passed=passed,
                                    binary_sha256=built[harness], log=path.name,
                                    elapsed_seconds=round(time.monotonic() - started, 3)))
                write_json(self.output / "replays.json", {"tests": results})
                if not passed:
                    raise ValueError(f"exact replay failed; full suite not started: {harness}::{name}")

    def execute(self, target: Path) -> bool:
        before = source_identity(self.root)
        write_json(self.output / "source.json", before)
        self.report("build", head=before["head"], lock_sha256=before["files"]["Cargo.lock"])
        build_log = self.output / "build.log"
        status = capture(self.root, self.lease, CARGO + ["--no-run", "--message-format=json"], build_log)
        if status:
            raise ValueError(f"compile failed with exit {status}; see {build_log}")
        paths = build_paths(build_log, target)
        built = identities(paths)
        listed = {}
        for index, (name, path) in enumerate(sorted(paths.items())):
            listing = self.output / f"listing-{index}.log"
            if capture(self.root, self.lease, [str(path), "--list"], listing):
                raise ValueError(f"failed to list tests: {name}")
            listed[name] = parse_listing(listing.read_bytes())
            if not listed[name]:
                raise ValueError(f"test harness is empty: {name}")
        write_json(self.output / "inputs.json", dict(source=before, binaries=built,
                   tests={name: sorted(ids) for name, ids in listed.items()}))
        self.report("replay")
        if source_identity(self.root) != before:
            raise ValueError("source or lock changed before exact replays")
        self.replay(paths, listed, built)
        if source_identity(self.root) != before or identities(paths) != built:
            raise ValueError("source, lock, or binaries changed before full verification")
        return self.full(paths, listed, built, before)

    def full(self, paths, listed, built, before) -> bool:
        self.report("full")
        log = self.output / "full.log"
        full_command = CARGO + ["--", "--test-threads=1"]
        status = capture_timed(self.root, self.lease, full_command, log, self.output / "timings.jsonl")
        raw = log.read_bytes()
        for harness, names in observed_failures(raw).items():
            self.known[harness] = sorted(set(self.known.get(harness, [])) | set(names))
        try:
            require_running(raw, self.root, paths)
            failures = parse_full(raw, listed)
            if (status == 0) != (not any(failures.values())):
                raise ValueError("Cargo exit code disagrees with reconciled test results")
            if source_identity(self.root) != before or identities(paths) != built:
                raise ValueError("source, lock, or binaries changed during full verification")
        except (ValueError, OSError, subprocess.SubprocessError) as error:
            self.report("incomplete", full_exit_code=status, reason=str(error))
            print(f"Incomplete full verification: {error}; {log}", file=sys.stderr)
            return False
        self.known = {name: failed for name, failed in failures.items() if failed}
        passed = status == 0 and not self.known
        self.report("passed" if passed else "failed", full_exit_code=status,
                    test_count=sum(map(len, listed.values())))
        if not passed:
            print(f"Full verification failed: {log}", file=sys.stderr)
        return passed


def status_message(directory: Path) -> str:
    latest = directory / "latest.json"
    if latest.exists():
        return latest.read_text(encoding="utf-8").rstrip("\n")
    registration = directory / "legacy.json"
    if not registration.exists():
        return "No recorded run."
    failures = legacy_failures(directory)
    return json.dumps(
        {"phase": "legacy-collected", "registration": str(registration), "known_failures": failures},
        ensure_ascii=False, indent=2, sort_keys=True,
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("run", "status", "register-legacy"))
    parser.add_argument("paths", nargs="*", type=Path)
    args = parser.parse_args()
    if len(args.paths) != (2 if args.action == "register-legacy" else 0):
        parser.error("register-legacy needs a result directory and compiler listing; other actions take no paths")
    try:
        if args.action == "status":
            print(status_message(STATE))
            return 0
        if args.action == "register-legacy":
            output, listing = (path.resolve(strict=True) for path in args.paths)
            if not output.is_dir() or not (output / "full_pc.log").is_file():
                raise ValueError("expected an existing full parity log")
            combined_listing(listing.read_bytes())
            with exclusive(STATE):
                registered = STATE / "legacy.json"
                if registered.exists() or (STATE / "latest.json").exists():
                    raise ValueError("previous run is already registered")
                write_json(registered, dict(output=str(output), listing=str(listing), listing_sha256=digest(listing)))
            return 0
        scratch = Path(os.environ["RUST_VERIFY_SCRATCH_DIR"]).resolve(strict=True)
        target = Path(os.environ["CARGO_TARGET_DIR"]).resolve(strict=False)
        if (target != scratch / "target" or scratch.is_relative_to(ROOT)
                or os.environ.get("CARGO_BUILD_JOBS") != "1"):
            raise ValueError("use the dedicated rust-verify target outside the checkout with one build job")
        with exclusive(STATE) as lease:
            run = Run(ROOT, STATE, lease)
            print(f"Parity verification evidence: {run.output}", flush=True)
            try:
                return 0 if run.execute(target) else 1
            except (ValueError, OSError, subprocess.SubprocessError) as error:
                run.report("blocked", reason=str(error))
                raise
    except (KeyError, ValueError, OSError, subprocess.SubprocessError) as error:
        print(f"Parity verification: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
