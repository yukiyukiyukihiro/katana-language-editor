"""Real filesystem checks; no mocked filesystem or hosted claim."""

import os
import subprocess
import tempfile
import unittest
from pathlib import Path

import kle_host_workflow_fs as safe


class WorkspaceFilesystemTests(unittest.TestCase):
    def test_regular_workspace_roots_and_files(self):
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary).resolve(strict=True)
            source, output = safe.roots(str(base), 123, 2)
            safe.create_files(source, {"opaque.txt": b"unit file"})
            self.assertEqual(safe.flat_files(source), {"opaque.txt": b"unit file"})
            safe.directory(output, fresh=True)
            self.assertFalse(output.exists())

    def test_existing_output_is_rejected_before_capture(self):
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary).resolve(strict=True)
            _, output = safe.roots(str(base), 123, 2)
            output.mkdir()
            with self.assertRaisesRegex(ValueError, "already exists"):
                safe.directory(output, fresh=True)
            self.assertEqual(list(output.iterdir()), [])

    def test_symlinked_ancestor_is_rejected_without_writes(self):
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary).resolve(strict=True)
            target = base / "target"
            target.mkdir()
            link = base / "alias"
            (target / "workspace").mkdir()
            link.symlink_to(target, target_is_directory=True)
            with self.assertRaisesRegex(ValueError, "linked or reparse"):
                safe.roots(str(link / "workspace"), 123, 2)
            self.assertEqual(list((target / "workspace").iterdir()), [])

    def test_linked_member_is_rejected_before_read(self):
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary).resolve(strict=True)
            source, _ = safe.roots(str(base), 123, 2)
            source.mkdir()
            target = base / "secret"
            target.write_bytes(b"not evidence")
            (source / "alias").symlink_to(target)
            with self.assertRaisesRegex(ValueError, "linked or reparse"):
                safe.flat_files(source)

    def test_source_basename_cannot_redirect_creation(self):
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary).resolve(strict=True)
            source, _ = safe.roots(str(base), 123, 2)
            with self.assertRaisesRegex(ValueError, "unsafe source file basename"):
                safe.create_files(source, {"../escaped": b"not evidence"})
            self.assertEqual(list(base.iterdir()), [])

    def test_windows_junction_ancestor_is_rejected_without_writes(self):
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary).resolve(strict=True)
            target, link = base / "target", base / "junction"
            (target / "workspace").mkdir(parents=True)
            subprocess.run(["cmd", "/c", "mklink", "/J", str(link), str(target)], check=True,
                           capture_output=True)
            try:
                with self.assertRaisesRegex(ValueError, "linked or reparse"):
                    safe.roots(str(link / "workspace"), 123, 2)
                self.assertEqual(list((target / "workspace").iterdir()), [])
            finally:
                os.rmdir(link)
