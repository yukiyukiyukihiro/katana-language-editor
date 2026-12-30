"""Pure CLI units: real local Git, substituted GitHub and Cargo boundaries."""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import cli
import git_io
from policy import PolicyError, Trailers

REPO = "acme/lock-only-fixture"
ISSUE = 17
METADATA = ("Upstream-Release", "Dependency-Update", "Validation")
CARGO_COMMAND = ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"]
MANIFEST = '[package]\nname = "fixture"\nversion = "0.1.0"\n'
LOCK = ('version = 4\n\n[[package]]\nname = "katana-ui-core"\n'
        'version = "{version}"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n'
        'checksum = "{checksum}"\n')


def issue_json(*, state="open", missing=None):
    body = "\n".join(f"{field}: fixture evidence" for field in METADATA if field != missing)
    return json.dumps(dict(number=ISSUE, html_url=f"https://github.com/{REPO}/issues/{ISSUE}",
                           state=state, body=body))


class DependencyCommitCliUnitTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.git("init", "-q")
        self.git("config", "user.name", "Dependency Fixture")
        self.git("config", "user.email", "dependency@example.invalid")
        self.git("config", "commit.gpgSign", "false")
        self.git("remote", "add", "origin", f"https://github.com/{REPO}.git")
        (self.root / "Cargo.toml").write_text(MANIFEST, encoding="utf-8")
        self.write_lock("0.4.0", "a" * 64)
        self.git("add", "Cargo.toml", "Cargo.lock")
        self.git("commit", "-qm", "Initial fixture")
        self.write_lock("0.5.0", "b" * 64)
        self.git("add", "Cargo.lock")
        self.git("commit", "-qm", "Lock-only katana adoption")
        self.commit = self.git("rev-parse", "HEAD").strip()
        self.assert_lock_only_adoption()

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.root, text=True,
                              capture_output=True, check=True).stdout

    def write_lock(self, version, checksum):
        (self.root / "Cargo.lock").write_text(
            LOCK.format(version=version, checksum=checksum), encoding="utf-8")

    def assert_lock_only_adoption(self):
        self.assertEqual(self.git("diff", "--name-only", "HEAD^", "HEAD").splitlines(),
                         ["Cargo.lock"])
        self.assertEqual(self.git("show", "HEAD:Cargo.toml"), MANIFEST)
        self.assertEqual(self.git("show", "HEAD^:Cargo.toml"), MANIFEST)
        self.assertTrue(cli.dependency_changed_in_commit(self.root, self.commit))

    def external_boundaries(self, raw, *, returncode=0):
        from types import SimpleNamespace
        from unittest.mock import Mock, patch

        api = Mock(return_value=raw)
        cargo = Mock(return_value=SimpleNamespace(
            returncode=returncode, stderr="locked resolution rejected"))
        self.enterContext(patch.object(cli, "github_api", api))
        self.enterContext(patch.object(cli, "subprocess", SimpleNamespace(run=cargo)))
        self.assertIs(git_io.subprocess, subprocess)
        self.assertIsNot(git_io.subprocess, cli.subprocess)
        self.assert_lock_only_adoption()
        return api, cargo

    def verify(self, downstream=ISSUE):
        return cli.verify_dependency_commit(
            self.root, self.commit, Trailers(issue=9, downstream_issue=downstream))

    def assert_issue_requested(self, api):
        api.assert_called_once_with(REPO, f"issues/{ISSUE}")

    def assert_cargo_requested(self, cargo):
        cargo.assert_called_once_with(CARGO_COMMAND, cwd=self.root,
                                      text=True, capture_output=True)

    def test_lock_only_missing_downstream_issue_rejects_without_external_calls(self):
        api, cargo = self.external_boundaries(issue_json())
        with self.assertRaisesRegex(PolicyError, "without Downstream-Issue"):
            self.verify(downstream=None)
        api.assert_not_called()
        cargo.assert_not_called()

    def test_lock_only_closed_issue_rejects_before_cargo(self):
        api, cargo = self.external_boundaries(issue_json(state="closed"))
        with self.assertRaisesRegex(PolicyError, "GitHub issue is not open"):
            self.verify()
        self.assert_issue_requested(api)
        cargo.assert_not_called()

    def test_lock_only_missing_issue_metadata_rejects_before_cargo(self):
        api, cargo = self.external_boundaries(issue_json())
        for field in METADATA:
            with self.subTest(field=field):
                api.return_value = issue_json(missing=field)
                with self.assertRaisesRegex(PolicyError, f"missing nonempty {field} metadata"):
                    self.verify()
                self.assert_issue_requested(api)
                cargo.assert_not_called()
                api.reset_mock()

    def test_lock_only_open_issue_metadata_accepts_exact_locked_cargo_command(self):
        api, cargo = self.external_boundaries(issue_json())
        self.assertIsNone(self.verify())
        self.assert_issue_requested(api)
        self.assert_cargo_requested(cargo)

    def test_repeated_adoption_still_checks_each_trailer_issue_and_locked_metadata(self):
        api, cargo = self.external_boundaries(issue_json())
        history = cli.PushDependencies(self.root)
        trailers = Trailers(issue=9, downstream_issue=ISSUE)
        for _ in range(2):
            cli.verify_dependency_commit(self.root, self.commit, trailers, history=history)
        self.assertEqual(2, api.call_count)
        self.assertEqual(2, cargo.call_count)
        with self.assertRaisesRegex(PolicyError, "without Downstream-Issue"):
            cli.verify_dependency_commit(self.root, self.commit, Trailers(9, None), history=history)
        api.return_value = issue_json(state="closed")
        with self.assertRaisesRegex(PolicyError, "GitHub issue is not open"):
            cli.verify_dependency_commit(self.root, self.commit, trailers, history=history)
        self.assertEqual(2, cargo.call_count)

    def test_lock_only_locked_metadata_failure_rejects(self):
        api, cargo = self.external_boundaries(issue_json(), returncode=1)
        with self.assertRaisesRegex(
                PolicyError, "cargo metadata --locked --no-deps failed: locked resolution rejected"):
            self.verify()
        self.assert_issue_requested(api)
        self.assert_cargo_requested(cargo)

    def test_lock_only_missing_tracked_lock_rejects_before_cargo(self):
        (self.root / "Cargo.lock").unlink()
        self.git("add", "Cargo.lock")
        self.git("commit", "-qm", "Remove tracked lock fixture")
        self.commit = self.git("rev-parse", "HEAD").strip()
        self.assert_lock_only_adoption()
        self.assertNotIn("Cargo.lock", self.git("ls-tree", "-r", "--name-only", "HEAD").splitlines())
        api, cargo = self.external_boundaries(issue_json())
        with self.assertRaisesRegex(PolicyError, "requires a tracked Cargo.lock"):
            self.verify()
        self.assert_issue_requested(api)
        cargo.assert_not_called()


if __name__ == "__main__":
    unittest.main()
