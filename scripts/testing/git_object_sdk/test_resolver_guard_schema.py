"""HOST unit data only. No E2E, ownership, Cargo, registry, or provenance claim."""

import json
import os
import unittest

from .prefixedsupport.resolver_case_inputs import prepare, scratch, create_file


G = M = F = A = IO = POST = SOURCE = BASE = None


class ResolverCase(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        global G, M, F, A, IO, POST, SOURCE, BASE
        G, M, F, A, IO, POST, SOURCE, BASE = prepare(cls, __file__)

    def setUp(self):
        self.fixture.configure_case(self)


class Files(ResolverCase):
    def setUp(self):
        super().setUp()
        self.path = scratch(self, BASE)

    file = create_file


class SchemaTests(Files):
    def test_duplicate(self):
        with self.assertRaises(ValueError):
            G.decode(b'{"a":1,"a":2}')

    def test_nonfinite(self):
        for case, token in ((0, b'NaN'), (1, b'Infinity'), (2, b'-Infinity'), (3, b'1e9999')):
            with self.subTest(case=case), self.assertRaises(ValueError):
                G.decode(token)

    def test_integer_overflow(self):
        with self.assertRaises(ValueError):
            G.decode(str(2 ** 64).encode())

    def test_depth(self):
        with self.assertRaises(ValueError):
            G.decode(b'[' * 34 + b'0' + b']' * 34)

    def test_json_byte_cap(self):
        with self.assertRaises(ValueError):
            G.decode(b' ' * (G.JSON_CAP + 1))

    def test_descriptor_extra_key(self):
        with self.assertRaises(ValueError):
            G.receipt(dict(path=str(self.file('x')), sha256='a' * 64, approved=True))

    def test_descriptor_same_bytes(self):
        path = self.file('raw')
        desc = G.descriptor(path)
        self.assertEqual(G.receipt(desc), b'unit fixture')
        path.write_bytes(b'changed')
        with self.assertRaises(ValueError):
            G.receipt(desc)

    def test_symlink(self):
        target = self.file('real')
        alias = self.path / 'alias'
        alias.symlink_to(target)
        with self.assertRaises(ValueError):
            G.read(alias)

    def test_parent_symlink(self):
        directory = self.path / 'real'
        directory.mkdir()
        (directory / 'x').write_bytes(b'x')
        alias = self.path / 'link'
        alias.symlink_to(directory, target_is_directory=True)
        with self.assertRaises(ValueError):
            G.read(alias / 'x')

    def test_exclusive_write(self):
        path = self.path / 'receipt.json'
        G.dump(path, dict(actual=False))
        with self.assertRaises(FileExistsError):
            G.dump(path, dict(actual=True))

    def test_access_time_is_not_content_mutation(self):
        path = self.file('access-time')
        os.utime(path, ns=(1, path.stat().st_mtime_ns))
        before = G.file_identity(path.stat())
        self.assertEqual(G.read(path), b'unit fixture')
        self.assertEqual(G.file_identity(path.stat()), before)

    def test_nul(self):
        self.assertEqual(G.nul(b'a\0b\0'), [b'a', b'b'])
        for case, raw in ((0, b'a'), (1, b'a\0a\0'), (2, b'\0')):
            with self.subTest(case=case), self.assertRaises(ValueError):
                G.nul(raw)

    def test_object_extra(self):
        with self.assertRaises(ValueError):
            G.keys(dict(a=1, skip=True), ('a',))
