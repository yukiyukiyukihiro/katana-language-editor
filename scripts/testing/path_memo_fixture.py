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


class PathMemoFixture:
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


    def warm_manifest(self):
        initial = manifest(self.root)
        for item in initial:
            self.assertIs(common.safe_path(item["path"]), True)
        self.assertEqual(manifest(self.root), initial)
        return initial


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
