import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


HELPER = Path(__file__).parent / "isolated-linux/reference_seed.py"


def run_git(path, *arguments):
    result = subprocess.run(
        ["git", "-C", str(path), *arguments],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull},
    )
    if result.returncode:
        raise AssertionError(
            f"fixture Git failed ({result.returncode}): {arguments!r}\n"
            f"{result.stdout}{result.stderr}"
        )
    return result.stdout.strip()


class IsolatedReferenceSeedTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name)
        self.source = self.root / "source"
        self.source.mkdir()
        run_git(self.source, "init", "--initial-branch=main")
        (self.source / "reference.txt").write_text("old snapshot\n", encoding="utf-8")
        run_git(self.source, "add", "reference.txt")
        self.commit("fixed source")
        self.revision = run_git(self.source, "rev-parse", "HEAD")
        self.tree = run_git(self.source, "rev-parse", "HEAD^{tree}")
        (self.source / "reference.txt").write_text("live snapshot\n", encoding="utf-8")
        run_git(self.source, "add", "reference.txt")
        self.commit("later source")
        (self.source / ".local-marker").write_text("must not be copied", encoding="utf-8")
        (self.source / "ignored.txt").write_text("ignored", encoding="utf-8")
        with (self.source / ".gitignore").open("a", encoding="utf-8") as ignored:
            ignored.write("ignored.txt\n")
        run_git(self.source, "config", "seed.test.marker", "source-local-config")
        self.manifest = self.root / "manifest.json"
        self.write_manifest()
        self.seed = self.root / "seed"

    def tearDown(self):
        self.temporary.cleanup()

    def commit(self, message):
        subprocess.run(
            [
                "git", "-C", str(self.source), "-c", "user.name=Seed Test",
                "-c", "user.email=seed@example.invalid", "-c", "commit.gpgsign=false",
                "commit", "-m", message,
            ],
            check=True,
            capture_output=True,
            text=True,
            env={**os.environ, "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull},
        )

    def write_manifest(self, schema="1", revision=None):
        self.manifest.write_text(
            json.dumps(
                {"schema_version": schema, "katana_revision": revision or self.revision}
            ),
            encoding="utf-8",
        )

    def invoke(self, operation, *arguments, environment=None):
        process_environment = os.environ.copy()
        if environment:
            process_environment.update(environment)
        return subprocess.run(
            [sys.executable, str(HELPER), operation, "--manifest", str(self.manifest), *map(str, arguments)],
            capture_output=True,
            text=True,
            check=False,
            env=process_environment,
        )

    def materialize(self, destination=None):
        return self.invoke(
            "materialize", "--source", self.source,
            "--destination", destination or self.seed,
        )

    def test_materializes_only_fixed_commit_and_verifies_seed(self):
        source_before = (run_git(self.source, "status", "--porcelain"), run_git(self.source, "rev-parse", "HEAD"))
        result = self.materialize()
        self.assertEqual(result.returncode, 0, result.stderr)
        record = json.loads(result.stdout)
        self.assertEqual(record["revision"], self.revision)
        self.assertEqual(record["head"], self.revision)
        self.assertEqual(record["tree"], self.tree)
        self.assertEqual((self.seed / "reference.txt").read_text(encoding="utf-8"), "old snapshot\n")
        self.assertFalse((self.seed / ".local-marker").exists())
        self.assertFalse((self.seed / "ignored.txt").exists())
        self.assertNotIn("source-local-config", run_git(self.seed, "config", "--local", "--list"))
        verify = self.invoke("verify", "--seed", self.seed)
        self.assertEqual(verify.returncode, 0, verify.stderr)
        source_after = (run_git(self.source, "status", "--porcelain"), run_git(self.source, "rev-parse", "HEAD"))
        self.assertEqual(source_after, source_before)

    def test_replace_ref_does_not_change_fixed_seed_or_source_state(self):
        before = self.source_state()
        run_git(self.source, "replace", self.revision, "HEAD")
        with_replace = self.source_state()
        self.assertNotEqual(with_replace, before)

        result = self.materialize()
        self.assertEqual(result.returncode, 0, result.stderr)
        record = json.loads(result.stdout)
        self.assertEqual(record["revision"], self.revision)
        self.assertEqual(record["tree"], self.tree)
        self.assertEqual(record["head"], self.revision)
        self.assertEqual(
            (self.seed / "reference.txt").read_bytes(), b"old snapshot\n"
        )
        self.assertEqual(self.source_state(), with_replace)
        self.assertEqual(
            run_git(self.source, "for-each-ref", "--format=%(refname)", "refs/replace"),
            f"refs/replace/{self.revision}",
        )

    def test_validate_does_not_create_outputs(self):
        output = self.root / "unused"
        result = self.invoke("validate", "--source", self.source)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertFalse(output.exists())

    def test_invalid_schema_revision_and_source_do_not_create_destination(self):
        cases = (
            ("0", self.revision, self.source),
            ("1", "A" * 40, self.source),
            ("1", "f" * 40, self.source),
            ("1", self.revision, self.root / "missing-source"),
        )
        for schema, revision, source in cases:
            with self.subTest(schema=schema, revision=revision, source=source):
                self.write_manifest(schema, revision)
                destination = self.root / f"rejected-{schema}-{revision[:4]}"
                result = self.invoke("materialize", "--source", source, "--destination", destination)
                self.assertNotEqual(result.returncode, 0)
                self.assertFalse(destination.exists())
        self.write_manifest()

    def test_existing_destination_and_symlink_are_preserved(self):
        existing = self.root / "existing"
        existing.mkdir()
        marker = existing / "keep"
        marker.write_text("untouched", encoding="utf-8")
        result = self.materialize(existing)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(marker.read_text(encoding="utf-8"), "untouched")
        target = self.root / "target"
        target.mkdir()
        link = self.root / "link"
        link.symlink_to(target, target_is_directory=True)
        result = self.materialize(link)
        self.assertNotEqual(result.returncode, 0)
        self.assertTrue(link.is_symlink())

    def source_state(self):
        return (
            run_git(self.source, "status", "--porcelain", "--untracked-files=all"),
            run_git(self.source, "ls-files", "--stage"),
            run_git(self.source, "config", "--local", "--list"),
            run_git(self.source, "rev-parse", "HEAD"),
            (self.source / "reference.txt").read_bytes(),
            tuple(
                sorted(
                    str(path.relative_to(self.source))
                    for path in self.source.rglob("*")
                    if path.is_file() or path.is_symlink()
                )
            ),
        )

    def test_source_and_symlinked_source_destinations_are_rejected_unchanged(self):
        linked_parent = self.root / "source-alias"
        linked_parent.symlink_to(self.source, target_is_directory=True)
        before = self.source_state()
        for destination in (self.source / "forbidden-seed", linked_parent / "alias-seed"):
            with self.subTest(destination=destination):
                result = self.materialize(destination)
                self.assertNotEqual(result.returncode, 0)
                self.assertFalse(destination.exists())
                self.assertEqual(self.source_state(), before)

    def test_user_template_environment_is_ignored(self):
        template = self.root / "user-template"
        hooks = template / "hooks"
        hooks.mkdir(parents=True)
        marker = self.root / "template-hook-ran"
        hook = hooks / "post-checkout"
        hook.write_text(f"#!/bin/sh\nprintf ran > '{marker}'\n", encoding="utf-8")
        hook.chmod(0o755)
        global_config = self.root / "user-gitconfig"
        global_config.write_text(
            f"[init]\n\ttemplateDir = {template}\n", encoding="utf-8"
        )
        result = self.invoke(
            "materialize",
            "--source",
            self.source,
            "--destination",
            self.seed,
            environment={
                "GIT_TEMPLATE_DIR": str(template),
                "GIT_CONFIG_GLOBAL": str(global_config),
            },
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertFalse(marker.exists())
        self.assertFalse((self.seed / ".git/hooks/post-checkout").exists())

    def test_verify_rejects_tampering_attached_head_and_remotes(self):
        result = self.materialize()
        self.assertEqual(result.returncode, 0, result.stderr)
        (self.seed / "reference.txt").write_text("tampered\n", encoding="utf-8")
        self.assertNotEqual(self.invoke("verify", "--seed", self.seed).returncode, 0)
        run_git(self.seed, "restore", "--", "reference.txt")
        run_git(self.seed, "switch", "-c", "attached")
        self.assertNotEqual(self.invoke("verify", "--seed", self.seed).returncode, 0)
        run_git(self.seed, "switch", "--detach", self.revision)
        run_git(self.seed, "remote", "add", "unexpected", str(self.source))
        self.assertNotEqual(self.invoke("verify", "--seed", self.seed).returncode, 0)

    def test_verify_rejects_untracked_ignored_and_alternates(self):
        result = self.materialize()
        self.assertEqual(result.returncode, 0, result.stderr)
        (self.seed / "new-file").write_text("untracked", encoding="utf-8")
        self.assertNotEqual(self.invoke("verify", "--seed", self.seed).returncode, 0)
        (self.seed / "new-file").unlink()
        exclude = self.seed / ".git/info/exclude"
        exclude.parent.mkdir(parents=True, exist_ok=True)
        exclude.write_text("hidden\n", encoding="utf-8")
        (self.seed / "hidden").write_text("ignored", encoding="utf-8")
        self.assertNotEqual(self.invoke("verify", "--seed", self.seed).returncode, 0)
        (self.seed / "hidden").unlink()
        alternates = self.seed / ".git/objects/info/alternates"
        alternates.parent.mkdir(parents=True, exist_ok=True)
        alternates.write_text(str(self.source / ".git/objects") + "\n", encoding="utf-8")
        self.assertNotEqual(self.invoke("verify", "--seed", self.seed).returncode, 0)

    def test_verify_rejects_gitfile_seed(self):
        gitfile_seed = self.root / "gitfile-seed"
        gitfile_seed.mkdir()
        (gitfile_seed / ".git").write_text("gitdir: nowhere\n", encoding="utf-8")
        self.assertNotEqual(self.invoke("verify", "--seed", gitfile_seed).returncode, 0)

    def test_verify_rejects_replace_refs_and_grafts_symlink(self):
        result = self.materialize()
        self.assertEqual(result.returncode, 0, result.stderr)
        replacement_ref = f"refs/replace/{self.revision}"
        run_git(self.seed, "fetch", "--depth=1", "--no-tags", str(self.source), "HEAD")
        replacement = run_git(self.seed, "rev-parse", "FETCH_HEAD")
        self.assertNotEqual(replacement, self.revision)
        run_git(self.seed, "update-ref", replacement_ref, replacement)
        self.assertNotEqual(self.invoke("verify", "--seed", self.seed).returncode, 0)
        run_git(self.seed, "pack-refs", "--all", "--prune")
        self.assertNotEqual(self.invoke("verify", "--seed", self.seed).returncode, 0)
        run_git(self.seed, "update-ref", "-d", replacement_ref)
        run_git(self.seed, "update-ref", "refs/heads/replacement", replacement)
        run_git(self.seed, "symbolic-ref", replacement_ref, "refs/heads/replacement")
        self.assertNotEqual(self.invoke("verify", "--seed", self.seed).returncode, 0)
        run_git(self.seed, "symbolic-ref", "--delete", replacement_ref)

        grafts = self.seed / ".git/info/grafts"
        grafts.parent.mkdir(parents=True, exist_ok=True)
        target = self.root / "grafts-target"
        target.write_text("", encoding="utf-8")
        grafts.symlink_to(target)
        self.assertNotEqual(self.invoke("verify", "--seed", self.seed).returncode, 0)


if __name__ == "__main__":
    unittest.main()
