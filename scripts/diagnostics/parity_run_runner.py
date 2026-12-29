import subprocess
import sys
import time
from pathlib import Path
from uuid import uuid4

from parity_run_core import (
    CARGO, HARNESSES, build_paths, identities, load_previous, require_running,
    source_identity, valid_exact,
)
from parity_run_state import digest, write_json
from parity_test_log import observed_failures, parse_full, parse_listing


def _capture(*args):
    import parity_run
    return parity_run.capture(*args)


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
                status = _capture(self.root, self.lease, command, path)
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
        status = _capture(
            self.root, self.lease, CARGO + ["--no-run", "--message-format=json"], build_log
        )
        if status:
            raise ValueError(f"compile failed with exit {status}; see {build_log}")
        paths = build_paths(build_log, target)
        built = identities(paths)
        listed = {}
        for index, (name, path) in enumerate(sorted(paths.items())):
            listing = self.output / f"listing-{index}.log"
            if _capture(self.root, self.lease, [str(path), "--list"], listing):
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
        import parity_run
        status = parity_run.capture_timed(
            self.root, self.lease, full_command, log, self.output / "timings.jsonl"
        )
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
