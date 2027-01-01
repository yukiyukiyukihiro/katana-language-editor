"""Regression tests against immutable commits in a real Git repository."""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from git_io import run_git
from policy import PolicyError
from push_dependencies import PushDependencies, cargo_inputs, dependency_changed_in_commit


class PushDependenciesTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        run_git(self.root, "init", "-q")
        run_git(self.root, "config", "user.name", "Fixture")
        run_git(self.root, "config", "user.email", "fixture@example.invalid")
        run_git(self.root, "config", "commit.gpgSign", "false")
        self.history = PushDependencies(self.root)

    def record(self, name, content):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
        run_git(self.root, "add", "-A")
        run_git(self.root, "commit", "-qm", "fixture")
        return run_git(self.root, "rev-parse", "HEAD").strip()

    def compare(self, oid, expected):
        self.assertEqual(expected, dependency_changed_in_commit(self.root, oid))
        self.assertEqual(expected, self.history.changed(oid))

    def test_parent_and_child_both_matter(self):
        member = "member/Cargo.toml"
        manifest = '[dependencies]\nkatana-ui-core = "0.8"\n'
        self.compare(self.record(member, manifest), True)
        self.compare(self.record("note", "one"), False)
        self.compare(self.record("note", "two"), False)
        self.compare(self.record(member, manifest.replace("0.8", "0.9")), True)
        self.compare(self.record(member, manifest), True)
        self.compare(self.record("note", "three"), False)
        (self.root / member).unlink()
        self.compare(self.record("moved/Cargo.toml", manifest), True)

    def test_lock_only_and_bad_manifest_cannot_reuse_success(self):
        lock = '[[package]]\nname="katana-ui-core"\nversion="0.8.0"\n'
        self.compare(self.record("Cargo.lock", lock), True)
        self.compare(self.record("note", "one"), False)
        self.compare(self.record("Cargo.lock", lock.replace("0.8", "0.9")), True)
        self.record("member/Cargo.toml", "[package")
        invalid = self.record("note", "two")
        for oid in (invalid, self.record("note", "three")):
            with self.assertRaises(PolicyError):
                self.history.changed(oid)

    def test_sdk_pins_and_odd_paths_have_distinct_inputs(self):
        docs = self.record("note", "one")
        pins = self.record("sdk/pins.json", "{}")
        member = self.record("a b/Cargo.toml", "")
        self.assertNotEqual(cargo_inputs(self.root, docs), cargo_inputs(self.root, pins))
        self.assertNotEqual(cargo_inputs(self.root, pins), cargo_inputs(self.root, member))

    def test_missing_objects_and_symbolic_names_fail_closed(self):
        self.record("note", "one")
        for revision in ("HEAD", "f" * 40):
            with self.assertRaises(PolicyError):
                self.history.changed(revision)
