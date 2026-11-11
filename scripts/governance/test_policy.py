import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from dependency import dependency_changed, dependency_entries
from cli import dependency_changed_in_commit, parse_push_lines
from cli import require_clean_worktree
from git_io import blob, changed_manifests, origin_identity, parse_git_trailers, run_git, tracked_manifests
from policy import PolicyError, parse_issue_json, require_open_issue, validate_ref


def git(root: Path, *args: str, input_text: str | None = None) -> str:
    result = subprocess.run(["git", *args], cwd=root, input=input_text, text=True, capture_output=True, check=True)
    return result.stdout


class GitFixtureTests(unittest.TestCase):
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


class LockfileAdoptionGitTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        git(self.root, "init", "-q")
        git(self.root, "config", "user.email", "test@example.com")
        git(self.root, "config", "user.name", "Test")

    def commit_files(self, files: dict[str, str]) -> str:
        for path, contents in files.items():
            target = self.root / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(contents, encoding="utf-8")
        git(self.root, "add", ".")
        git(self.root, "commit", "-qm", "fixture")
        return git(self.root, "rev-parse", "HEAD").strip()

    def test_root_and_member_release_version_changes_are_not_adoption(self):
        files = {
            "Cargo.toml": '[package]\nname = "katana-language-editor"\nversion = "0.1.0"\n[workspace]\nmembers = ["member"]\n',
            "member/Cargo.toml": '[package]\nname = "katana-language-editor-egui"\nversion = "0.1.0"\n',
            "Cargo.lock": 'version = 4\n[[package]]\nname = "katana-language-editor"\nversion = "0.1.0"\n[[package]]\nname = "katana-language-editor-egui"\nversion = "0.1.0"\n',
        }
        self.commit_files(files)
        commit = self.commit_files({path: value.replace("0.1.0", "0.2.0") for path, value in files.items()})
        self.assertFalse(dependency_changed_in_commit(self.root, commit))

    def test_local_package_serde_resolution_strings_are_not_adoption(self):
        lock = 'version = 4\n[[package]]\nname = "katana-language-editor"\nversion = "0.1.0"\ndependencies = ["serde 1.0.0"]\n[[package]]\nname = "katana-language-editor-egui"\nversion = "0.1.0"\ndependencies = ["serde 1.0.0"]\n[[package]]\nname = "serde"\nversion = "1.0.0"\n'
        self.commit_files({
            "Cargo.toml": '[package]\nname = "katana-language-editor"\nversion = "0.1.0"\n[workspace]\nmembers = ["member"]\n[dependencies]\nserde = "1"\n',
            "member/Cargo.toml": '[package]\nname = "katana-language-editor-egui"\nversion = "0.1.0"\n[dependencies]\nserde = "1"\n',
            "Cargo.lock": lock,
        })
        commit = self.commit_files({"Cargo.lock": lock.replace("1.0.0", "1.1.0")})
        self.assertFalse(dependency_changed_in_commit(self.root, commit))

    def test_same_name_registry_package_is_still_adoption(self):
        lock = 'version = 4\n[[package]]\nname = "katana-language-editor"\nversion = "0.1.0"\n[[package]]\nname = "katana-language-editor"\nversion = "0.3.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "aaa"\n'
        self.commit_files({
            "Cargo.toml": '[package]\nname = "katana-language-editor"\nversion = "0.1.0"\n',
            "Cargo.lock": lock,
        })
        commit = self.commit_files({"Cargo.lock": lock.replace("0.3.0", "0.4.0").replace('"aaa"', '"bbb"')})
        self.assertTrue(dependency_changed_in_commit(self.root, commit))

    def test_external_path_package_is_not_excluded_by_untracked_manifest(self):
        lock = 'version = 4\n[[package]]\nname = "katana-language-editor"\nversion = "0.1.0"\n[[package]]\nname = "katana-ui-core"\nversion = "0.3.0"\n'
        self.commit_files({
            "Cargo.toml": '[package]\nname = "katana-language-editor"\nversion = "0.1.0"\n[dependencies]\nkatana-ui-core = { path = "../katana-ui-core" }\n',
            "Cargo.lock": lock,
        })
        commit = self.commit_files({"Cargo.lock": lock.replace("0.3.0", "0.4.0")})
        untracked = self.root / "untracked/Cargo.toml"
        untracked.parent.mkdir()
        untracked.write_text('[package]\nname = "katana-ui-core"\nversion = "0.4.0"\n', encoding="utf-8")
        self.assertTrue(dependency_changed_in_commit(self.root, commit))

    def test_each_revision_uses_its_own_local_package_names(self):
        files = {
            "Cargo.toml": '[package]\nname = "katana-old-editor"\nversion = "0.1.0"\n',
            "Cargo.lock": 'version = 4\n[[package]]\nname = "katana-old-editor"\nversion = "0.1.0"\n',
        }
        self.commit_files(files)
        commit = self.commit_files({path: value.replace("katana-old-editor", "katana-new-editor") for path, value in files.items()})
        self.assertFalse(dependency_changed_in_commit(self.root, commit))

    def test_malformed_tracked_member_manifest_fails_closed(self):
        self.commit_files({"Cargo.toml": '[workspace]\nmembers = ["member"]\n', "member/Cargo.toml": '[package]\nname = "katana-member"\n'})
        commit = self.commit_files({"member/Cargo.toml": '[package\nname = "katana-member"\n'})
        with self.assertRaises(PolicyError):
            dependency_changed_in_commit(self.root, commit)

    def test_invalid_tracked_package_name_fails_closed(self):
        self.commit_files({"Cargo.toml": '[workspace]\nmembers = ["member"]\n', "member/Cargo.toml": '[package]\nname = "katana-member"\n'})
        commit = self.commit_files({"member/Cargo.toml": '[package]\nname = 123\n'})
        with self.assertRaises(PolicyError):
            dependency_changed_in_commit(self.root, commit)


class PolicyFixtureTests(unittest.TestCase):
    def test_push_input_requires_records_and_normal_deletion_marker(self):
        with self.assertRaises(PolicyError):
            parse_push_lines("")
        parsed = parse_push_lines(f"(delete) {'0' * 40} refs/heads/release/old {'a' * 40}\n")
        self.assertEqual(parsed[0][0], "(delete)")
        with self.assertRaises(PolicyError):
            parse_push_lines(f"(delete) {'a' * 40} refs/heads/release/old {'b' * 40}\n")

    def test_issue_json_requires_exact_issue_shape(self):
        raw = '{"number":9,"html_url":"https://github.com/acme/repo/issues/9","state":"open","body":""}'
        self.assertEqual(parse_issue_json(raw, expected_number=9, expected_repo="acme/repo"), ("open", ""))
        for bad in ("not json", '{"number":14,"html_url":"https://github.com/acme/repo/issues/14","state":"open","body":""}', '{"number":true,"html_url":"https://github.com/acme/repo/issues/1","state":"open","body":""}', '{"number":9,"html_url":"https://github.com/other/repo/issues/9","state":"open","body":""}', '{"number":9,"html_url":"https://github.com/acme/repo/issues/9","state":"open","body":null}', '{"number":9,"html_url":"https://github.com/acme/repo/issues/9","state":"open","body":"","pull_request":{}}'):
            with self.subTest(bad=bad), self.assertRaises(PolicyError):
                require_open_issue(bad, expected_number=9, expected_repo="acme/repo")

    def test_metadata_requires_nonempty_same_line_values(self):
        fields = ["Upstream-Release", "Dependency-Update", "Validation"]
        for empty in fields:
            body = "\n".join(f"{name}: {'value' if name != empty else ''}" for name in fields)
            raw = json.dumps({"number": 9, "html_url": "https://github.com/acme/repo/issues/9", "state": "open", "body": body})
            with self.subTest(empty=empty), self.assertRaises(PolicyError):
                require_open_issue(raw, expected_number=9, expected_repo="acme/repo", metadata=True)

    def test_refs_allow_nondefault_deletion_but_require_release_updates(self):
        oid = "a" * 40
        zero = "0" * 40
        validate_ref("refs/heads/release/v0.1.0", "main", oid, zero)
        validate_ref("refs/heads/issue/9", "main", oid, zero)
        for ref, old, new in (("refs/heads/main", oid, oid), ("refs/heads/topic", oid, oid), ("refs/tags/v1", oid, zero), ("refs/heads/release/x", "a" * 40, "b" * 64), ("refs/heads/release/x", oid, "0" * 64)):
            with self.subTest(ref=ref), self.assertRaises(PolicyError):
                validate_ref(ref, "main", old, new)
        with self.assertRaises(PolicyError):
            validate_ref("refs/heads/release/x..y", "main", oid, oid)


if __name__ == "__main__":
    unittest.main()
