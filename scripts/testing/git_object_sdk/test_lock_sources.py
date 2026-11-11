"""Public Cargo.lock Git edge references remain exact and unambiguous."""

import unittest

from . import evidence as E


class LockSourceTests(unittest.TestCase):
    def setUp(self):
        self.base = "git+https://github.com/lapce/winit?rev=" + "a" * 40
        self.key = ("dpi", "0.1.2", self.base + "#" + "a" * 40)
        self.packages = {self.key: {}}

    def test_lock_git_edge_omitted_commit_matches_one_exact_url_query_and_identity(self):
        self.assertEqual(E.dependency(f"dpi 0.1.2 ({self.base})", self.packages), self.key)

    def test_lock_git_edge_omitted_commit_cannot_hide_multiple_commits(self):
        packages = {**self.packages, ("dpi", "0.1.2", self.base + "#" + "b" * 40): {}}
        with self.assertRaisesRegex(ValueError, "ambiguous/dangling"):
            E.dependency(f"dpi 0.1.2 ({self.base})", packages)

    def test_lock_git_edge_different_revision_query_rejected(self):
        with self.assertRaisesRegex(ValueError, "ambiguous/dangling"):
            E.dependency(f"dpi 0.1.2 ({self.base.replace('a' * 40, 'b' * 40)})", self.packages)

    def test_lock_git_edge_wrong_explicit_commit_not_stripped(self):
        with self.assertRaisesRegex(ValueError, "ambiguous/dangling"):
            E.dependency(f"dpi 0.1.2 ({self.base}#{'b' * 40})", self.packages)

    def test_lock_git_edge_wrong_name_or_version_rejected(self):
        for text in (f"other 0.1.2 ({self.base})", f"dpi 0.1.3 ({self.base})"):
            with self.subTest(text=text), self.assertRaisesRegex(ValueError, "ambiguous/dangling"):
                E.dependency(text, self.packages)

    def test_lock_git_edge_missing_or_malformed_resolved_commit_not_guessed(self):
        for suffix in ("", "#main", "#" + "x" * 40):
            packages = {("dpi", "0.1.2", self.base + suffix): {}}
            with self.subTest(suffix=suffix):
                if not suffix:
                    self.assertEqual(E.dependency(f"dpi 0.1.2 ({self.base})", packages)[0], "dpi")
                else:
                    with self.assertRaisesRegex(ValueError, "ambiguous/dangling"):
                        E.dependency(f"dpi 0.1.2 ({self.base})", packages)
