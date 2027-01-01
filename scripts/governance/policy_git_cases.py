import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from dependency import dependency_changed, dependency_entries
from cli import dependency_changed_in_commit, parse_push_lines, require_clean_worktree
from git_io import blob, changed_manifests, origin_identity, parse_git_trailers, run_git, tracked_manifests
from policy import PolicyError, parse_issue_json, require_open_issue, validate_ref


def git(root: Path, *args: str, input_text: str | None = None) -> str:
    result = subprocess.run(["git", *args], cwd=root, input=input_text, text=True, capture_output=True, check=True)
    return result.stdout


class GitFixtureTests:


    def test_fixed_sdk_manifests_do_not_count_as_adoption(self):
        sdk_root = Path(__file__).resolve().parents[1] / (
            "testing/git_object_sdk/prefixedsupport/resources/relevant-git-v1"
        )
        manifest = "builder-inputs/retained/manifest-candidates/Cargo.toml"
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            git(root, "init", "-q")
            git(root, "config", "user.email", "test@example.com")
            git(root, "config", "user.name", "Test")
            (root / "Cargo.toml").write_text("[workspace]\nmembers = []\n")
            git(root, "add", "Cargo.toml")
            git(root, "commit", "-qm", "initial")
            relative = sdk_root.relative_to(Path(__file__).resolve().parents[2])
            fixture = root / relative / manifest
            fixture.parent.mkdir(parents=True)
            fixture.write_bytes((sdk_root / manifest).read_bytes())
            (root / relative / "pins.json").write_bytes((sdk_root / "pins.json").read_bytes())
            git(root, "add", ".")
            git(root, "commit", "-qm", "retained SDK fixture")
            self.assertFalse(dependency_changed_in_commit(root, "HEAD"))
            self.assertNotIn((relative / manifest).as_posix(), tracked_manifests(root, "HEAD"))
            (root / "Cargo.toml").write_text(f'[workspace]\nmembers = ["{(relative / Path(manifest).parent).as_posix()}"]\n')
            git(root, "commit", "-qam", "use retained path as a workspace member")
            self.assertIn((relative / manifest).as_posix(), tracked_manifests(root, "HEAD"))
            (root / "Cargo.toml").write_text("[workspace]\nmembers = []\n")
            fixture.write_text('[dependencies]\nkatana-ui-core = "0.6"\n')
            git(root, "commit", "-qam", "modify the retained manifest")
            self.assertIn((relative / manifest).as_posix(), tracked_manifests(root, "HEAD"))
            self.assertTrue(dependency_changed_in_commit(root, "HEAD"))

    def test_git_trailer_parser_and_blob_error_classification(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            git(root, "init", "-q")
            git(root, "config", "user.email", "test@example.com")
            git(root, "config", "user.name", "Test")
            (root / "Cargo.toml").write_text("[dependencies]\nkatana-ui-core = \"0.4\"\n", encoding="utf-8")
            git(root, "add", ".")
            git(root, "commit", "-qm", "Subject\n\nIssue: #9")
            commit = git(root, "rev-parse", "HEAD").strip()
            trailers = parse_git_trailers(root, git(root, "show", "-s", "--format=%B", commit))
            self.assertEqual(trailers.issue, 9)
            self.assertIsNone(trailers.downstream_issue)
            self.assertIsNone(blob(root, commit, "missing.toml"))
            with self.assertRaises(PolicyError):
                blob(root, "not-a-revision", "Cargo.toml")

    def test_workspace_alias_resolves_root_package_and_ignores_metadata(self):
        member = b'''[package]\nname = "member"\n[dependencies]\nui = { workspace = true }\n[package.metadata.dependencies]\nfake = { package = "katana-fake", version = "1" }\n'''
        self.assertEqual(len(dependency_entries(member, {"ui": {"package": "katana-ui-core", "version": "0.4"}})), 1)
        changed = member.replace(b"0.4", b"0.5")
        self.assertTrue(dependency_changed(member, changed, before_workspace={"ui": {"package": "katana-ui-core", "version": "0.4"}}, after_workspace={"ui": {"package": "katana-ui-core", "version": "0.5"}}))
        self.assertFalse(dependency_changed(member, member, before_workspace={"ui": {"package": "katana-ui-core", "version": "0.4"}}, after_workspace={"ui": {"package": "katana-ui-core", "version": "0.4"}}))

    def test_dependency_overrides_and_legitimate_target_tables(self):
        root = b'''[workspace.dependencies]\nui = { package = "katana-ui-core", version = "0.4", default-features = false }\n'''
        before = b'''[dependencies]\nui = { workspace = true, features = ["x"], optional = true }\n[dev-dependencies]\nkatana-dev = "1"\n[target.'cfg(unix)'.build-dependencies]\nkatana-build = "1"\n[target.'cfg(unix)'.metadata.dependencies]\nkatana-ignored = "1"\n'''
        after = before.replace(b'["x"]', b'["y"]').replace(b'katana-dev = "1"', b'katana-dev = "2"')
        self.assertTrue(dependency_changed(before, after, before_workspace=root, after_workspace=root))
        self.assertEqual(len(dependency_entries(before, {"ui": {"package": "katana-ui-core", "version": "0.4", "default-features": False}})), 3)

    def test_invalid_workspace_inheritance_fails_closed(self):
        with self.assertRaises(PolicyError):
            dependency_entries(b'[dependencies]\nui = { workspace = true }\n', {})
        with self.assertRaises(PolicyError):
            dependency_entries(b'[workspace.dependencies]\nui = { workspace = true }\n', {"ui": {"workspace": True}})

    def test_manifest_history_detects_workspace_alias_change(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            git(root, "init", "-q")
            git(root, "config", "user.email", "test@example.com")
            git(root, "config", "user.name", "Test")
            (root / "Cargo.toml").write_text('[workspace]\nmembers = ["member"]\n[workspace.dependencies]\nui = { package = "katana-ui-core", version = "0.4" }\n', encoding="utf-8")
            (root / "member").mkdir()
            (root / "member/Cargo.toml").write_text('[package]\nname = "member"\n[dependencies]\nui = { workspace = true }\n', encoding="utf-8")
            git(root, "add", ".")
            git(root, "commit", "-qm", "initial")
            parent = git(root, "rev-parse", "HEAD").strip()
            (root / "Cargo.toml").write_text((root / "Cargo.toml").read_text(encoding="utf-8").replace("0.4", "0.5"), encoding="utf-8")
            git(root, "commit", "-qam", "update")
            commit = git(root, "rev-parse", "HEAD").strip()
            self.assertTrue(changed_manifests(root, parent, commit))

    def test_lock_only_katana_resolution_change_is_dependency_adoption(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            git(root, "init", "-q")
            git(root, "config", "user.email", "test@example.com")
            git(root, "config", "user.name", "Test")
            (root / "Cargo.toml").write_text("[package]\nname = \"fixture\"\nversion = \"0.1.0\"\n", encoding="utf-8")
            (root / "Cargo.lock").write_text('version = 4\n\n[[package]]\nname = "katana-ui-core"\nversion = "0.4.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "aaa"\n', encoding="utf-8")
            git(root, "add", ".")
            git(root, "commit", "-qm", "initial")
            (root / "Cargo.lock").write_text('version = 4\n\n[[package]]\nname = "katana-ui-core"\nversion = "0.5.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "bbb"\n', encoding="utf-8")
            git(root, "add", "Cargo.lock")
            git(root, "commit", "-qm", "lock-only KatanA update")
            commit = git(root, "rev-parse", "HEAD").strip()
            self.assertTrue(dependency_changed_in_commit(root, commit))

    def test_lock_only_unrelated_resolution_change_is_not_dependency_adoption(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            git(root, "init", "-q")
            git(root, "config", "user.email", "test@example.com")
            git(root, "config", "user.name", "Test")
            (root / "Cargo.toml").write_text("[package]\nname = \"fixture\"\nversion = \"0.1.0\"\n", encoding="utf-8")
            (root / "Cargo.lock").write_text('version = 4\n\n[[package]]\nname = "katana-ui-core"\nversion = "0.4.0"\nchecksum = "aaa"\n\n[[package]]\nname = "serde"\nversion = "1.0.0"\nchecksum = "ccc"\n', encoding="utf-8")
            git(root, "add", ".")
            git(root, "commit", "-qm", "initial")
            (root / "Cargo.lock").write_text('version = 4\n\n[[package]]\nname = "katana-ui-core"\nversion = "0.4.0"\nchecksum = "aaa"\n\n[[package]]\nname = "serde"\nversion = "1.1.0"\nchecksum = "ddd"\n', encoding="utf-8")
            git(root, "add", "Cargo.lock")
            git(root, "commit", "-qm", "unrelated lock update")
            commit = git(root, "rev-parse", "HEAD").strip()
            self.assertFalse(dependency_changed_in_commit(root, commit))

    def test_origin_requires_anchored_github_identity(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            git(root, "init", "-q")
            git(root, "remote", "add", "origin", "https://github.com/acme/repo.git")
            self.assertEqual(origin_identity(root), "acme/repo")
            git(root, "remote", "set-url", "origin", "https://evilgithub.com/acme/repo.git")
            with self.assertRaises(PolicyError):
                origin_identity(root)

    def test_clean_worktree_and_stash_are_required_by_push_gate(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            git(root, "init", "-q")
            git(root, "config", "user.email", "test@example.com")
            git(root, "config", "user.name", "Test")
            (root / "tracked").write_text("clean\n", encoding="utf-8")
            git(root, "add", ".")
            git(root, "commit", "-qm", "initial")
            require_clean_worktree(root)
            (root / "untracked").write_text("dirty\n", encoding="utf-8")
            with self.assertRaises(PolicyError):
                require_clean_worktree(root)
            (root / "untracked").unlink()
            (root / "tracked").write_text("stashed\n", encoding="utf-8")
            git(root, "stash", "push", "-qm", "fixture")
            with self.assertRaises(PolicyError):
                require_clean_worktree(root)
            with self.assertRaises(PolicyError):
                run_git(root, "check-ref-format", "refs/heads/release/")

    def test_verify_clean_worktree_cli_uses_real_git_state(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            git(root, "init", "-q")
            git(root, "config", "user.email", "test@example.com")
            git(root, "config", "user.name", "Test")
            tracked = root / "tracked"
            tracked.write_text("clean\n", encoding="utf-8")
            git(root, "add", ".")
            git(root, "commit", "-qm", "initial")
            cli = Path(__file__).resolve().with_name("cli.py")

            def verify() -> subprocess.CompletedProcess[str]:
                return subprocess.run(
                    [sys.executable, "-B", str(cli), "verify-clean-worktree"],
                    cwd=root, text=True, capture_output=True, check=False,
                )

            self.assertEqual(verify().returncode, 0)
            git(root, "update-index", "--chmod=+x", "tracked")
            self.assertEqual(verify().returncode, 1)
            git(root, "update-index", "--chmod=-x", "tracked")
            self.assertEqual(verify().returncode, 0)
            tracked.write_text("dirty\n", encoding="utf-8")
            self.assertEqual(verify().returncode, 1)
            tracked.write_text("clean\n", encoding="utf-8")
            (root / "untracked").write_text("untracked\n", encoding="utf-8")
            self.assertEqual(verify().returncode, 1)
