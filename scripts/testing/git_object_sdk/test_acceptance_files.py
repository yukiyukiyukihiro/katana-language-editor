"""Finite synthetic evidence tests, not build or live guard success."""

import json
from pathlib import Path
import unittest

from . import msrv_files as F
from . import msrv_capture_io as IO

from .prefixedsupport.normal_entry_fixtures import module_fixture
from .prefixedsupport.acceptance_files import scratch, create_file


def setUpModule():
    global RUN
    RUN = module_fixture(__file__).run


class Case(unittest.TestCase):
    def setUp(self):
        self.path = scratch(self, RUN)

    file = create_file


class FileTests(Case):
    def test_raw_bytes_hash(self):
        file = self.file("bytes")
        descriptor = F.descriptor(file)
        self.assertEqual(F.receipt(descriptor), b"fixture\x00raw\xff")

    def test_duplicate_json_rejected(self):
        with self.assertRaises(ValueError):
            F.load(self.file("bad.json", b'{"a":1,"a":2}'))

    def test_nonfinite_json_rejected(self):
        with self.assertRaises(ValueError):
            F.load(self.file("bad.json", b'{"a":NaN}'))

    def test_symlink_rejected(self):
        target = self.file("target")
        alias = self.path / "alias"
        alias.symlink_to(target)
        with self.assertRaises(ValueError):
            F.read(alias)

    def test_exclusive_write(self):
        path = self.path / "exclusive"
        F.write(path, b"first")
        with self.assertRaises(FileExistsError):
            F.write(path, b"second")
        self.assertEqual(F.read(path), b"first")

    def test_final_seal_no_self_cycle(self):
        path = self.path / "seal.json"
        required = F.inventory([self.file("evidence")])
        F.seal(path, required)
        F.verify_seal(path, required)
        with self.assertRaises(ValueError):
            F.seal(self.path / "other.json", {str(self.path / "other.json"): "a" * 64})

    def test_missing_extra_and_mutated_seal(self):
        path = self.path / "seal.json"
        required = F.inventory([self.file("evidence")])
        F.seal(path, required)
        for case, value in (("missing", {}), ("extra", {**required, str(self.path / "extra"): "a" * 64})):
            with self.subTest(case=case):
                with self.assertRaises(ValueError):
                    F.verify_seal(path, value)
        Path(next(iter(required))).write_bytes(b"changed")
        with self.assertRaises(ValueError):
            F.verify_seal(path, required)

    def test_duplicate_conflicting_descriptor(self):
        with self.assertRaises(ValueError):
            F.merge({"same": "a"}, {"same": "b"})

    def test_transitive_raw_closure_not_only_top_json(self):
        raw = F.descriptor(self.file("raw"))
        inner = F.dump(self.path / "inner.json", {"raw": raw})
        outer = F.dump(self.path / "outer.json", {"inner": inner})
        closure = F.closure(outer, within=self.path)
        self.assertEqual(set(closure), {raw["path"], inner["path"], outer["path"]})
        self.assertEqual(closure, IO.receipt_closure(outer, self.path))

    def test_unrelated_json_is_raw_source_not_descriptor(self):
        ordinary = self.file("source.json", b"not JSON; raw source bytes")
        source = F.inventory([ordinary])
        self.assertEqual(F.closure({"source_files": source}), {})

    def test_foreign_frame_receipt_rejected(self):
        inner = self.path / "inside"
        inner.mkdir()
        raw = F.descriptor(self.file("outside.raw"))
        with self.assertRaises(ValueError):
            F.closure(raw, within=inner)

    def test_source_inventory_os_error_is_not_silently_skipped(self):
        hidden = self.path / "hidden"
        hidden.mkdir()
        (hidden / "unreadable.rs").write_bytes(b"hidden source")
        hidden.chmod(0)
        try:
            with self.assertRaises(PermissionError):
                F.tree_files(self.path)
        finally:
            hidden.chmod(0o700)

    def source_fixture(self):
        repo, output = self.path / "repo", self.path / "repo/attempt"
        helper = output / "frame/controller/source_freeze.py"
        helper.parent.mkdir(parents=True)
        helper.write_bytes(b"helper")
        source = repo / "src/module.rs"
        source.parent.mkdir()
        source.write_bytes(b"module")
        names = [b"src/module.rs"]
        (output / "source-paths.sorted.nul").write_bytes(b"\0".join(names) + b"\0")
        (output / "source.sha256").write_text(F.sha(source) + "  src/module.rs\n" + F.sha(helper) + "  " + str(helper) + "\n")
        return repo, output, source, helper

    def test_all_local_map_from_nul_and_native_hashes(self):
        repo, output, source, helper = self.source_fixture()
        self.assertEqual(F.root_sources(repo, output), F.inventory([source, helper]))

    def test_metadata_snapshot_does_not_replace_all_source(self):
        repo, output, source, helper = self.source_fixture()
        source.write_bytes(b"changed module, metadata snapshot unchanged")
        with self.assertRaises(ValueError):
            F.root_sources(repo, output)

    def test_source_duplicate_missing_extra_rejected(self):
        repo, output, source, helper = self.source_fixture()
        original = (output / "source.sha256").read_bytes()
        for case, value in (("duplicate", original + original), ("missing", original.splitlines(keepends=True)[0]),
                            ("extra", original + b"a" * 64 + b"  extra\n")):
            (output / "source.sha256").write_bytes(value)
            with self.subTest(case=case):
                with self.assertRaises(ValueError):
                    F.root_sources(repo, output)

    def test_source_nul_unsorted_duplicate_rejected(self):
        repo, output, source, helper = self.source_fixture()
        for value in (b"src/module.rs", b"src/module.rs\0src/module.rs\0", b"z\0a\0"):
            (output / "source-paths.sorted.nul").write_bytes(value)
            with self.subTest(value=value):
                with self.assertRaises(ValueError):
                    F.root_sources(repo, output)
