"""実FS上の生成物整理UNIT回帰。UIやRustの成立証拠ではない。"""

import os
from pathlib import Path
import subprocess
import tempfile
import time
import unittest


def setUpModule():
    global clean, journal_writer
    from scripts.cleanup_storybook_test_artifacts import clean, journal_writer


class StorybookArtifactCleanupTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name).resolve()
        self.cutoff = time.time_ns() - 7 * 24 * 60 * 60 * 1_000_000_000
        self.old = self.cutoff - 1_000_000_000
        child = subprocess.Popen(["/usr/bin/true"])
        child.wait()
        self.dead_pid = child.pid
        self.events = []

    def known_name(self, prefix="contract-check"):
        return f"{prefix}-{self.dead_pid}-0"

    def run_cleanup(self, apply=False):
        return clean(self.root, self.cutoff, apply, self.events.append)

    def artifact(self, name=None):
        if name is None:
            name = self.known_name()
        path = self.root / name
        path.mkdir()
        (path / "frame.png").write_bytes(b"generated cache")
        for entry in (path / "frame.png", path):
            os.utime(entry, ns=(self.old, self.old))
        return path

    def test_dry_run_keeps_files_and_apply_removes_only_known_old_generated_directory(self):
        old = self.artifact()
        unknown = self.artifact("user-document")
        bare = self.artifact("contract-check")
        dry = self.run_cleanup()
        self.assertEqual(len(dry["candidates"]), 1)
        self.assertEqual(dry["removed"], [])
        self.assertTrue((old / "frame.png").is_file())
        applied = self.run_cleanup(True)
        self.assertIsNone(applied["error"])
        self.assertEqual(applied["removed"], [str(old)])
        self.assertFalse(old.exists())
        self.assertEqual((unknown / "frame.png").read_bytes(), b"generated cache")
        self.assertTrue(bare.exists())

    def test_recent_nested_file_and_active_pid_are_kept(self):
        recent = self.artifact(self.known_name("motion-plan"))
        (recent / "frame.png").write_bytes(b"recent")
        live = self.artifact(f"interaction-roundtrip-{os.getpid()}-0")
        report = self.run_cleanup(True)
        self.assertEqual(report["removed"], [])
        self.assertEqual({item["reason"] for item in report["skipped"]},
                         {"recent-content", "live-pid"})
        self.assertTrue(recent.exists())
        self.assertTrue(live.exists())

    def test_explicit_preservation_only_narrows_candidates(self):
        kept = self.artifact()
        removable = self.artifact(self.known_name("motion-plan"))
        report = clean(self.root, self.cutoff, True, self.events.append, [kept.name])
        self.assertIsNone(report["error"])
        self.assertEqual(report["removed"], [str(removable)])
        self.assertTrue((kept / "frame.png").is_file())
        self.assertIn({"path": str(kept), "reason": "explicit-preserve"}, report["skipped"])

    def test_exited_real_producer_legacy_and_timestamp_names_are_removed(self):
        child = subprocess.Popen(["/usr/bin/true"])
        child.wait()
        old = self.artifact(f"contract-check-{child.pid}-0")
        stamped = self.artifact(f"navigation-input-{child.pid}-1792000000000000000-0")
        report = self.run_cleanup(True)
        self.assertIsNone(report["error"])
        self.assertEqual(set(report["removed"]), {str(old), str(stamped)})

    def test_symlink_candidate_and_symlink_content_are_rejected_without_removal(self):
        outside = self.root / "outside"
        outside.mkdir()
        (outside / "source.txt").write_text("keep", encoding="utf-8")
        link = self.root / self.known_name()
        link.symlink_to(outside, target_is_directory=True)
        with self.assertRaisesRegex(ValueError, "physical generated"):
            self.run_cleanup(True)
        link.unlink()
        candidate = self.artifact()
        (candidate / "link").symlink_to(outside, target_is_directory=True)
        with self.assertRaisesRegex(ValueError, "filesystem entry"):
            self.run_cleanup(True)
        self.assertTrue(candidate.exists())
        self.assertEqual((outside / "source.txt").read_text(encoding="utf-8"), "keep")

    def test_replacement_at_original_name_after_quarantine_is_preserved(self):
        old = self.artifact()

        def record(event):
            self.events.append(event)
            if event["stage"] == "quarantined":
                old.mkdir()
                (old / "new.txt").write_text("fresh", encoding="utf-8")

        report = clean(self.root, self.cutoff, True, record)
        self.assertIsNone(report["error"])
        self.assertEqual((old / "new.txt").read_text(encoding="utf-8"), "fresh")
        self.assertFalse((old / "frame.png").exists())

    def test_change_inside_quarantine_is_kept_without_deletion(self):
        old = self.artifact()

        def record(event):
            self.events.append(event)
            if event["stage"] == "quarantined":
                Path(event["quarantine"]).joinpath("new.txt").write_text("fresh", encoding="utf-8")

        report = clean(self.root, self.cutoff, True, record)
        self.assertIn("changed", report["error"])
        self.assertEqual(report["removed"], [])
        kept = Path(self.events[-1]["quarantine"])
        self.assertTrue((kept / "frame.png").is_file())
        self.assertEqual((kept / "new.txt").read_text(encoding="utf-8"), "fresh")
        self.assertEqual(self.events[-1]["stage"], "quarantine-kept-validation-failed")

    def test_replacement_before_rename_is_quarantined_and_never_deleted(self):
        old = self.artifact()
        displaced = self.root / "displaced"

        def record(event):
            self.events.append(event)
            if event["stage"] == "rename-intent":
                old.rename(displaced)
                old.mkdir()
                (old / "new.txt").write_text("fresh", encoding="utf-8")

        report = clean(self.root, self.cutoff, True, record)
        self.assertIsNotNone(report["error"])
        self.assertEqual(report["removed"], [])
        self.assertTrue((displaced / "frame.png").is_file())
        kept = Path(self.events[-1]["quarantine"])
        self.assertEqual((kept / "new.txt").read_text(encoding="utf-8"), "fresh")

    def test_failed_completion_journal_keeps_attempt_and_partial_evidence(self):
        old = self.artifact()
        with (self.root / "audit.jsonl").open("x", encoding="utf-8") as stream:
            writer = journal_writer(stream)

            def record(event):
                if event["stage"] == "deleted":
                    stream.close()
                writer(event)

            report = clean(self.root, self.cutoff, True, record)
        self.assertIsNotNone(report["error"])
        self.assertEqual(report["attempted"], [str(old)])
        self.assertEqual(report["partial_possible"], [str(old)])
        self.assertFalse(old.exists())
        self.assertIn("delete-intent", (self.root / "audit.jsonl").read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
