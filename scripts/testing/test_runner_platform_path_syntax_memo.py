"""Pure syntax memo equivalence and real-FS freshness; prepared, not executed."""

from pathlib import Path, PurePosixPath
import tempfile
import unittest

import path_syntax_test_inputs
from runner_platform import common
from runner_platform.collection_admission import manifest
from runner_platform.sources import checked, source_files

INVALID_PATHS = ("", "/a.txt", "a//b", "a/./b", "a/../b", "a\\b", "C:a",
                 "a\0.md", "a\n.md", "a\x7f.md")
VALID_PATHS = (".", "a.txt", "scripts/testing/sample.data", "\u65e5\u672c\u8a9e/\u00e9.py",
               "\u00e9.py", "e\u0301.py", "\ud800.py")


class FixedPathLike:
    def __fspath__(self):
        return "scripts/testing/sample.data"


class RaisingPathLike:
    def __fspath__(self):
        raise RuntimeError("original path conversion error")


def outcome(function, value):
    try:
        result = function(value)
    except Exception as error:
        return "raise", type(error), error.args
    return "return", type(result), result


def typed_cases():
    return (("str_subclass", path_syntax_test_inputs.UnhashableText("a.txt")),
            ("path", Path("a.txt")), ("pure_path", PurePosixPath("a.txt")),
            ("pathlike", FixedPathLike()), ("raising_pathlike", RaisingPathLike()),
            ("none", None), ("bytes", b"a.txt"), ("int", 7),
            ("bool", True), ("unhashable_list", ["a.txt"]))


class PathSyntaxMemoTests(unittest.TestCase):
    def setUp(self):
        common._safe_path_cached.cache_clear()
        self.addCleanup(common._safe_path_cached.cache_clear)
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.base = Path(temporary.name).resolve()
        self.root = self.base / "checkout"
        self.testing = self.root / "scripts/testing"
        self.testing.mkdir(parents=True)
        self.path = self.testing / "sample.data"
        self.path.write_bytes(b"original")
        (self.root / ".gitignore").write_text("tmp\n", encoding="utf-8")

    def test_fixed_path_corpus_matches_original_body_cold_warm_and_clear(self):
        for value in INVALID_PATHS + VALID_PATHS:
            with self.subTest(value=value):
                expected = outcome(common._safe_path_uncached, value)
                self.assertEqual(outcome(common.safe_path, value), expected)
                self.assertEqual(outcome(common.safe_path, value), expected)
                common._safe_path_cached.cache_clear()
                self.assertEqual(outcome(common.safe_path, value), expected)
        self.assertTrue(all(common.safe_path(value) is False for value in INVALID_PATHS))
        self.assertTrue(all(common.safe_path(value) is True for value in VALID_PATHS))

    def test_nonexact_string_types_preserve_return_or_exception_without_cache(self):
        for label, value in typed_cases():
            with self.subTest(kind=label):
                before = common._safe_path_cached.cache_info()
                expected = outcome(common._safe_path_uncached, value)
                self.assertEqual(outcome(common.safe_path, value), expected)
                self.assertEqual(outcome(common.safe_path, value), expected)
                self.assertEqual(common._safe_path_cached.cache_info(), before)

    def test_bool_only_entry_bound_and_eviction_preserve_results(self):
        limit = common.PATH_SYNTAX_CACHE_MAXSIZE
        for index in range(limit + 1):
            value = f"scripts/input-{index}.data"
            self.assertIs(type(common.safe_path(value)), bool)
            self.assertEqual(common.safe_path(value), common._safe_path_uncached(value))
        info = common._safe_path_cached.cache_info()
        self.assertEqual(info.maxsize, limit)
        self.assertEqual(info.currsize, limit)
        self.assertEqual(info.misses, limit + 1)
        before = common.safe_path("scripts/input-0.data")
        common._safe_path_cached.cache_clear()
        self.assertIs(common.safe_path("scripts/input-0.data"), before)

    def test_length_boundary_limits_retention_not_path_acceptance(self):
        text = "x" * common.PATH_SYNTAX_CACHE_MAX_CHARS
        self.assertIs(common.safe_path(text), True)
        self.assertEqual(common._safe_path_cached.cache_info().currsize, 1)
        before = common._safe_path_cached.cache_info()
        self.assertIs(common.safe_path(text + "x"), True)
        self.assertEqual(common._safe_path_cached.cache_info(), before)
        prefix = "a//"
        invalid = prefix + "x" * (common.PATH_SYNTAX_CACHE_MAX_CHARS - len(prefix))
        self.assertIs(common.safe_path(invalid), False)
        self.assertEqual(common._safe_path_cached.cache_info().currsize, 2)

    def test_long_valid_invalid_and_unicode_strings_bypass_cache_without_length_limit(self):
        text = "x" * (common.PATH_SYNTAX_CACHE_MAX_CHARS + 1)
        for label, value in (("valid", text), ("invalid", text + "/../bad"),
                             ("unicode", "\U0001f680" * len(text))):
            with self.subTest(kind=label):
                before = common._safe_path_cached.cache_info()
                expected = outcome(common._safe_path_uncached, value)
                self.assertEqual(outcome(common.safe_path, value), expected)
                self.assertEqual(outcome(common.safe_path, value), expected)
                self.assertEqual(common._safe_path_cached.cache_info(), before)
        self.assertIs(common.safe_path(text), True)
        self.assertIs(common.safe_path(text + "/../bad"), False)

    def test_unknown_strings_and_distinct_unicode_content_use_distinct_keys(self):
        values = ("\u00e9.py", "e\u0301.py", "new-unknown-a.py", "new-unknown-b.py", "new//bad.py")
        for value in values:
            expected = common._safe_path_uncached(value)
            self.assertIs(common.safe_path(value), expected)
        first = common._safe_path_cached.cache_info()
        self.assertEqual(first.misses, len(values))
        self.assertEqual(first.currsize, len(values))
        for value in values:
            self.assertIs(common.safe_path(value), common._safe_path_uncached(value))
        self.assertEqual(common._safe_path_cached.cache_info().hits, len(values))
        self.assertIs(common.safe_path("new//bad.py"), False)

    def warm_manifest(self):
        initial = manifest(self.root)
        for item in initial:
            self.assertIs(common.safe_path(item["path"]), True)
        self.assertEqual(manifest(self.root), initial)
        return initial

    def test_new_isolated_process_starts_with_empty_private_cache(self):
        import subprocess
        import sys
        from runner_platform.collection_contract import CHILD_SECONDS

        self.assertIs(common.safe_path("parent-only-warmed.data"), True)
        self.assertGreater(common._safe_path_cached.cache_info().currsize, 0)
        script = ("import sys; sys.path.insert(0, sys.argv[1]); "
                  "from runner_platform import common; "
                  "assert common._safe_path_cached.cache_info().currsize == 0")
        result = subprocess.run([sys.executable, "-I", "-S", "-B", "-c", script,
            str(Path(__file__).resolve().parent)], capture_output=True, check=False,
            timeout=CHILD_SECONDS)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, b"")

    def test_warmed_syntax_keeps_changed_added_removed_files_fresh(self):
        initial = self.warm_manifest()
        self.path.write_bytes(b"changed")
        changed = manifest(self.root)
        self.assertNotEqual(changed, initial)
        item = next(item for item in changed if item["path"] == "scripts/testing/sample.data")
        self.assertEqual(item["sha256"], common.digest(b"changed"))
        added = self.testing / "added.data"
        self.assertIs(common.safe_path("scripts/testing/added.data"), True)
        added.write_bytes(b"added")
        with_added = manifest(self.root)
        self.assertNotEqual(with_added, changed)
        self.assertIn("scripts/testing/added.data", {item["path"] for item in with_added})
        added.unlink()
        self.assertEqual(manifest(self.root), changed)
        self.path.unlink()
        self.assertNotEqual(manifest(self.root), changed)
        self.assertNotIn("scripts/testing/sample.data", {item["path"] for item in manifest(self.root)})

    def assert_link_rejected(self, relative, target, directory=False):
        self.assertIs(common.safe_path(relative), True)
        link = self.root / relative
        link.symlink_to(target, target_is_directory=directory)
        try:
            with self.assertRaisesRegex(common.InventoryError, "symlink"):
                checked(self.root, link)
            with self.assertRaisesRegex(common.InventoryError, "symlink"):
                source_files(self.root)
            with self.assertRaisesRegex(common.InventoryError, "symlink"):
                manifest(self.root)
        finally:
            link.unlink()

    def test_warmed_file_directory_excluded_and_broken_symlinks_still_reject(self):
        self.warm_manifest()
        outside = self.base / "outside"
        outside.mkdir()
        external_file = outside / "external.data"
        external_file.write_bytes(b"outside")
        cases = (("file", "scripts/testing/linked.data", external_file, False),
                 ("directory", "scripts/testing/linked", outside, True),
                 ("excluded_directory", "scripts/testing/target", outside, True),
                 ("broken", "scripts/testing/broken.data", outside / "missing", False))
        for label, relative, target, directory in cases:
            with self.subTest(kind=label):
                self.assert_link_rejected(relative, target, directory)

    def test_warmed_intermediate_directory_symlink_still_rejects(self):
        self.warm_manifest()
        scripts = self.root / "scripts"
        saved = self.root / "saved-scripts"
        scripts.rename(saved)
        scripts.symlink_to(saved, target_is_directory=True)
        try:
            with self.assertRaisesRegex(common.InventoryError, "symlink"):
                checked(self.root, self.path)
            with self.assertRaisesRegex(common.InventoryError, "symlink"):
                manifest(self.root)
        finally:
            scripts.unlink()
            saved.rename(scripts)

    def test_warmed_named_input_nonfile_still_rejects(self):
        self.warm_manifest()
        ignore = self.root / ".gitignore"
        ignore.unlink()
        ignore.mkdir()
        with self.assertRaisesRegex(common.InventoryError, "non-file input"):
            source_files(self.root)
        with self.assertRaisesRegex(common.InventoryError, "non-file input"):
            manifest(self.root)

    def test_warmed_invalid_escape_paths_never_become_accepted(self):
        self.warm_manifest()
        for value in ("../outside", "scripts/../outside", "/outside"):
            with self.subTest(value=value):
                self.assertIs(common.safe_path(value), False)
                self.assertIs(common.safe_path(value), False)
        with self.assertRaisesRegex(common.InventoryError, "unsafe source path"):
            checked(self.root, self.root / "../outside")
        with self.assertRaises(ValueError):
            checked(self.root, self.base / "outside")


if __name__ == "__main__":
    unittest.main()
