import json
import unittest
from isolated_seed_fixture import SeedFixture, run_git


class IsolatedReferenceSeedTests(SeedFixture, unittest.TestCase):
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
