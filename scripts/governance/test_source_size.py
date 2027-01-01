import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


GATE = Path(__file__).with_name("source_size.py").resolve()


class SourceSize(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.env = os.environ.copy()
        for name in subprocess.check_output(["git", "rev-parse", "--local-env-vars"], text=True).splitlines():
            self.env.pop(name, None)
        self.git("init", "-q")

    def git(self, *args):
        subprocess.run(["git", *args], cwd=self.root, env=self.env, check=True)

    def gate(self, *args):
        return subprocess.run(
            [sys.executable, str(GATE), *args], cwd=self.root, env=self.env,
            capture_output=True, text=True, timeout=10,
        )

    def test_physical_lines_inside_and_outside_standard_roots(self):
        names = [
            "tools/a/tests/x.rs", ".github/workflows/x.yml", "Justfile", "test.py",
            "drivers/test.sh", "Dockerfile", "scripts/entry", "ast.inc", "rules.just",
        ]
        for name in names:
            path = self.root / name
            path.parent.mkdir(exist_ok=True, parents=True)
            path.write_bytes(b"#!/bin/sh\r\n" + b"x\r\n" * 199)
        self.assertEqual(self.gate().returncode, 0)
        for name in names:
            path = self.root / name
            path.write_bytes(path.read_bytes() + b"x")
        failure = self.gate()
        self.assertEqual(failure.returncode, 1)
        self.assertEqual(failure.stderr.count("201 lines exceeds 200"), len(names))

    def test_packaged_scripts_without_shebang_use_both_gates(self):
        (self.root / "other.py").write_bytes(b"pass\n")
        names = ["fixture.py.data", "nested/worker.sh.data", "resolver-capture.data"]
        for name in names:
            path = self.root / name
            path.parent.mkdir(exist_ok=True, parents=True)
            path.write_bytes(b"x\n" * 200 + b"x")
        self.git("add", ".")
        for args in [(), ("--staged",)]:
            failure = self.gate(*args)
            self.assertEqual(failure.returncode, 1)
            for name in names:
                self.assertIn(f"{Path(name)}: 201 lines exceeds 200", failure.stderr)

    def test_index_bytes_not_worktree_bytes(self):
        path = self.root / "source with spaces.py"
        path.write_bytes(b"x\n" * 201)
        self.git("add", ".")
        path.write_bytes(b"x\n" * 200)
        self.assertEqual(self.gate().returncode, 0)
        self.assertIn("201 lines exceeds 200", self.gate("--staged").stderr)
        self.git("add", ".")
        path.write_bytes(b"x\n" * 201)
        self.assertEqual(self.gate("--staged").returncode, 0)
        self.assertEqual(self.gate().returncode, 1)

    def test_missing_tracked_input_cannot_pass(self):
        doc = self.root / "README.md"
        doc.write_bytes(b"documentation")
        path = self.root / "missing.rs"
        path.write_bytes(b"x")
        self.git("add", ".")
        doc.unlink()
        self.assertEqual(self.gate().returncode, 0)
        path.unlink()
        self.assertIn("missing.rs", self.gate().stderr)
