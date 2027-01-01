from contextlib import redirect_stderr
from io import StringIO
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import parity_run
from parity_run_state import digest, exclusive, source_identity, write_json


UNIT = "unittests src/main.rs"
INTEGRATION = "tests/egui_reference_delete.rs"
KNOWN = "module::known"
OBSERVED = "module::observed"
PARTIAL = "module::partial"


def exact_log(name=KNOWN, filtered=2):
    return (
        f"running 1 test\ntest {name} ... ok\n\n"
        f"test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; "
        f"{filtered} filtered out; finished in 0.01s\n"
    ).encode()


def interrupted_log(binary):
    return (
        f"     Running {UNIT} ({binary})\n\nrunning 2 tests\n"
        f"test {OBSERVED} ... FAILED\ntest {PARTIAL} ... FAILED"
    ).encode()


def cargo_artifacts(paths):
    return "".join(
        json.dumps(dict(reason="compiler-artifact", executable=str(paths[harness]),
                        target=dict(kind=[kind], name=name), profile=dict(test=True))) + "\n"
        for (kind, name), harness in parity_run.HARNESSES.items()
    )


class ParityRunFixture(unittest.TestCase):
    def setUp(self):
        directory = TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.scratch = Path(directory.name).resolve()
        self.root = self.scratch / "checkout"
        self.root.mkdir()
        self.state = self.scratch / "state"
        self.state.mkdir()

    def git(self, *args):
        subprocess.run(["git", *args], cwd=self.root, check=True, capture_output=True)

    def create_checkout(self):
        source = self.root / "main.rs"
        lock = self.root / "Cargo.lock"
        source.write_text("fn main() {}\n", encoding="utf-8")
        lock.write_text("version = 4\n", encoding="utf-8")
        self.git("init", "--quiet")
        self.git("add", "main.rs", "Cargo.lock")
        self.git("-c", "user.name=Parity Unit", "-c", "user.email=parity@example.invalid",
                 "-c", "commit.gpgsign=false", "-c", "core.hooksPath=" + str(self.scratch / "no-hooks"),
                 "commit", "--quiet", "-m", "fixture")
        return source, lock

    def previous(self, known, phase="failed"):
        run = "a" * 32
        directory = self.state / run
        directory.mkdir()
        write_json(self.state / "latest.json", dict(run=run, phase=phase, known_failures=known))
        return directory

    def binaries(self):
        target = self.scratch / "private-target"
        target.mkdir()
        paths = {UNIT: target / "parity-harness", INTEGRATION: target / "reference-harness"}
        for harness, binary in paths.items():
            binary.write_bytes(harness.encode())
        return target, paths
