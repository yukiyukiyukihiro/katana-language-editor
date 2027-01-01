"""Finite synthetic evidence tests, not build or live guard success."""

import hashlib
import unittest

from . import msrv_files as F
from . import msrv_git as Git

from .prefixedsupport.normal_entry_fixtures import module_fixture
from .prefixedsupport.acceptance_files import scratch, create_file


def setUpModule():
    global RUN
    RUN = module_fixture(__file__).run


class Case(unittest.TestCase):
    def setUp(self):
        self.path = scratch(self, RUN)

    file = create_file


class GitTests(Case):
    def fixture(self):
        self.source = self.path / "package"
        self.source.mkdir()
        self.manifest = self.source / "Cargo.toml"
        self.manifest.write_bytes(b"[package]\nname='finite'\n")
        blob = b"blob " + str(self.manifest.stat().st_size).encode() + b"\0" + self.manifest.read_bytes()
        self.blob_oid = hashlib.sha1(blob).digest()
        self.objects = {}
        def obj(kind, payload):
            raw = kind.encode() + b" " + str(len(payload)).encode() + b"\0" + payload
            oid = hashlib.sha1(raw).hexdigest()
            self.objects[oid] = F.descriptor(self.file(oid + ".gitobj", raw))
            return oid
        tree = obj("tree", b"100644 Cargo.toml\0" + self.blob_oid)
        commit = obj("commit", b"tree " + tree.encode() + b"\nauthor finite\n\nfinite\n")
        self.record = {"revision": commit, "package_path": ".", "objects": self.objects}

    def test_exact_pinned_object_and_complete_package_tree(self):
        self.fixture()
        self.assertEqual(Git.package_tree(self.record, self.source), F.inventory([self.manifest]))

    def test_git_blob_bytes_mismatch(self):
        self.fixture()
        self.manifest.write_bytes(b"changed")
        with self.assertRaises(ValueError):
            Git.package_tree(self.record, self.source)

    def test_git_extra_untracked_file_rejected(self):
        self.fixture()
        (self.source / "untracked.rs").write_bytes(b"untracked")
        with self.assertRaises(ValueError):
            Git.package_tree(self.record, self.source)

    def test_git_revision_or_object_tamper_rejected(self):
        self.fixture()
        self.record["revision"] = "f" * 40
        with self.assertRaises(KeyError):
            Git.package_tree(self.record, self.source)

    def test_git_symlink_source_rejected(self):
        self.fixture()
        extra = self.source / "link.rs"
        extra.symlink_to(self.manifest)
        with self.assertRaises(ValueError):
            Git.package_tree(self.record, self.source)

    def test_git_executable_mode_mismatch(self):
        self.fixture()
        self.manifest.chmod(0o700)
        with self.assertRaises(ValueError):
            Git.package_tree(self.record, self.source)

    def test_git_path_escape_rejected(self):
        self.fixture()
        self.record["package_path"] = "../escape"
        with self.assertRaises(ValueError):
            Git.package_tree(self.record, self.source)

    def test_git_missing_object_not_hash_receipt_success(self):
        self.fixture()
        self.objects[self.record["revision"]]["sha256"] = "a" * 64
        with self.assertRaises(ValueError):
            Git.package_tree(self.record, self.source)
