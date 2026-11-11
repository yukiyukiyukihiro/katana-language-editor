"""Fixture lifecycle UNIT tests; constructed leaf errors are not process proof."""

import tempfile
import unittest
from pathlib import Path

from workspace_content_oracle_fixture_lease import owned_workspace
from workspace_content_oracle_process import LeafCleanupError


class FixtureLeaseTests(unittest.TestCase):
    def test_removes_real_fixture_after_success(self):
        with tempfile.TemporaryDirectory() as frame:
            with owned_workspace(frame) as path:
                (path / "doc.md").write_bytes(b"original")
            self.assertFalse(path.exists())

    def test_keeps_original_failure_after_confirmed_cleanup(self):
        failure = ValueError("unit rejection")
        with tempfile.TemporaryDirectory() as frame:
            with self.assertRaises(ValueError) as raised:
                with owned_workspace(frame) as path:
                    (path / "doc.md").write_bytes(b"original")
                    raise failure
            self.assertIs(raised.exception, failure)
            self.assertFalse(path.exists())

    def test_retains_workspace_only_for_unconfirmed_leaf_ownership(self):
        failure = LeafCleanupError(TimeoutError("unit"), ["unit owner unknown"],
                                   None, {}, False)
        with tempfile.TemporaryDirectory() as frame:
            with self.assertRaises(LeafCleanupError) as raised:
                with owned_workspace(frame) as path:
                    (path / "doc.md").write_bytes(b"original")
                    raise failure
            self.assertIs(raised.exception, failure)
            self.assertEqual((path / "doc.md").read_bytes(), b"original")
            self.assertEqual(failure.retained_workspace, path)
            self.assertIn("retained workspace", str(failure))

    def test_removes_workspace_when_leaf_error_confirms_ownership_released(self):
        failure = LeafCleanupError(TimeoutError("unit"), ["unit cancellation"],
                                   None, {}, True)
        with tempfile.TemporaryDirectory() as frame:
            with self.assertRaises(LeafCleanupError) as raised:
                with owned_workspace(frame) as path:
                    (path / "doc.md").write_bytes(b"original")
                    raise failure
            self.assertIs(raised.exception, failure)
            self.assertFalse(path.exists())

    def test_reports_real_cleanup_failure_together_with_original_failure(self):
        with tempfile.TemporaryDirectory() as temporary:
            frame = Path(temporary)
            with self.assertRaisesRegex(RuntimeError, "unit rejection.*tempFS cleanup"):
                with owned_workspace(frame) as path:
                    path.rename(frame / "original-directory")
                    path.write_bytes(b"unexpected file replacing owned directory")
                    raise ValueError("unit rejection")
            self.assertTrue(path.is_file())
            self.assertTrue((frame / "original-directory").is_dir())


if __name__ == "__main__":
    unittest.main()
