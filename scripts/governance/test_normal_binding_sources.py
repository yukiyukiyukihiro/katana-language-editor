"""通常実行の観測元と補助処理を一緒に検証する。"""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "testing"))

from runner_platform.common import InventoryError, digest
from runner_platform.normal_binding_sources import ALIAS_JOIN, JOIN_SUPPORT, SUPPORT, verify_sources


class NormalBindingSourceTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve()
        self.prepare(ALIAS_JOIN)

    def prepare(self, relative):
        self.relative = relative
        self.source = self.root / relative
        self.source.parent.mkdir(parents=True, exist_ok=True)
        self.source.write_bytes(b"root")
        self.support = {}
        for name in SUPPORT[relative]:
            path = self.source.parent / name
            path.parent.mkdir(exist_ok=True)
            path.write_bytes(name.encode())
            self.support[name] = digest(path.read_bytes())
        self.binding = {"source_sha256": digest(b"root"), "support_sha256": self.support}
        self.check_sources()

    def check_sources(self):
        verify_sources(self.root, self.relative + "::Example.test_case", self.binding)

    def test_main_and_each_support_byte_change_is_rejected(self):
        for relative, required in SUPPORT.items():
            self.prepare(relative)
            for path in [self.source, *(self.source.parent / name for name in required)]:
                with self.subTest(source=relative, path=path.name):
                    before = path.read_bytes()
                    path.write_bytes(before + b" ")
                    with self.assertRaisesRegex(InventoryError, "differs"):
                        self.check_sources()
                    path.write_bytes(before)

    def test_support_from_another_review_group_is_rejected(self):
        for relative in SUPPORT:
            self.prepare(relative)
        for relative in SUPPORT:
            self.prepare(relative)
            for other in SUPPORT.keys() - {relative}:
                with self.subTest(source=relative, other=other):
                    with self.assertRaisesRegex(InventoryError, "support domain"):
                        verify_sources(self.root, other, self.binding)

    def test_missing_file_and_symlink_to_identical_bytes_are_rejected(self):
        path = self.source.parent / JOIN_SUPPORT[-1]
        target = path.with_suffix(".backup")
        path.rename(target)
        with self.assertRaises(FileNotFoundError):
            self.check_sources()
        path.symlink_to(target)
        with self.assertRaisesRegex(InventoryError, "symlink"):
            self.check_sources()

    def test_missing_extra_and_malformed_support_domains_are_rejected(self):
        for invalid in ({}, dict(self.support, extra=digest(b"")), list(self.support)):
            with self.subTest(invalid=invalid):
                self.binding["support_sha256"] = invalid
                with self.assertRaisesRegex(InventoryError, "support domain"):
                    self.check_sources()

    def test_different_module_cannot_reuse_the_same_support(self):
        other = "scripts/testing/test_other.py"
        (self.root / other).write_bytes(b"root")
        with self.assertRaisesRegex(InventoryError, "support domain"):
            verify_sources(self.root, other, self.binding)
        del self.binding["support_sha256"]
        verify_sources(self.root, other, self.binding)
