import hashlib
import io
from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch

from cursor_stdlib_source import ARCHIVE_PREFIX, authenticate_stdlib_boundaries

MEMBER = "library/core/src/lib.rs"
SOURCE = b"fn first() {}\n"


def _span(start, end):
    return dict(start=dict(line=0, character=start), end=dict(line=0, character=end))


class StdlibSourceTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.path = self.root / "lib/rustlib/src/rust" / MEMBER
        self.path.parent.mkdir(parents=True)
        self.path.write_bytes(SOURCE)
        self.archive = self.root / "rust-src.tar.xz"
        with tarfile.open(self.archive, "w:xz") as target:
            entry = tarfile.TarInfo(f"{ARCHIVE_PREFIX}/{MEMBER}")
            entry.size = len(SOURCE)
            target.addfile(entry, io.BytesIO(SOURCE))
        self.sha256 = hashlib.sha256(self.archive.read_bytes()).hexdigest()
        self.boundary = dict(reason="outside_locked_registry_sources", item=dict(
            uri=self.path.as_uri(), name="first", range=_span(0, 13), selectionRange=_span(3, 8)))

    def test_attaches_source_evidence_and_keeps_the_boundary(self):
        with patch("cursor_stdlib_source.ARCHIVE_SHA256", self.sha256):
            authenticate_stdlib_boundaries([self.boundary], self.root, self.archive)
        proof = self.boundary["authenticated_definition"]
        self.assertEqual(self.boundary["reason"], "outside_locked_registry_sources")
        self.assertEqual(proof["member"], MEMBER)
        self.assertEqual(proof["archive_sha256"], self.sha256)
        self.assertEqual(proof["source_sha256"], hashlib.sha256(SOURCE).hexdigest())

    def test_rejects_an_unpinned_archive(self):
        with self.assertRaisesRegex(ValueError, "pinned Rust"):
            authenticate_stdlib_boundaries([self.boundary], self.root, self.archive)
        self.assertNotIn("authenticated_definition", self.boundary)

    def test_rejects_changed_local_source(self):
        self.path.write_bytes(SOURCE.replace(b"first", b"other"))
        with patch("cursor_stdlib_source.ARCHIVE_SHA256", self.sha256):
            with self.assertRaisesRegex(ValueError, "local standard-library target differs"):
                authenticate_stdlib_boundaries([self.boundary], self.root, self.archive)
        self.assertNotIn("authenticated_definition", self.boundary)


    def test_rejects_a_different_definition_name(self):
        self.boundary["item"]["name"] = "other"
        with patch("cursor_stdlib_source.ARCHIVE_SHA256", self.sha256):
            with self.assertRaisesRegex(ValueError, "definition identifier differs"):
                authenticate_stdlib_boundaries([self.boundary], self.root, self.archive)
        self.assertNotIn("authenticated_definition", self.boundary)
