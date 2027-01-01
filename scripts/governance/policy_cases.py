import json
import subprocess
import tempfile
import unittest
from pathlib import Path

from dependency import dependency_changed, dependency_entries
from cli import dependency_changed_in_commit, parse_push_lines, require_clean_worktree
from git_io import blob, changed_manifests, tracked_manifests
from policy import PolicyError, parse_issue_json, require_open_issue, validate_ref


def git(root: Path, *args: str, input_text: str | None = None) -> str:
    result = subprocess.run(["git", *args], cwd=root, input=input_text, text=True, capture_output=True, check=True)
    return result.stdout


class LockfileAdoptionGitTests:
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


class PolicyFixtureTests:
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
