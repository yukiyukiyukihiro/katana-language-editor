"""HOST unit data only. No E2E, ownership, Cargo, registry, or provenance claim."""

import copy
import json
import unittest

from .prefixedsupport.resolver_case_inputs import prepare, lock


G = M = F = A = IO = POST = SOURCE = BASE = None


class ResolverCase(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        global G, M, F, A, IO, POST, SOURCE, BASE
        G, M, F, A, IO, POST, SOURCE, BASE = prepare(cls, __file__)

    def setUp(self):
        self.fixture.configure_case(self)


def packages(after=False):
    return [dict(name=name, version=row[1 if after else 0], source=G.REGISTRY_SOURCE,
                 checksum=row[2] if after else 'a' * 64)
            for name, row in G.KNOWN.items()]


class DiffTests(ResolverCase):
    def diff(self, extra_before=(), extra_after=()):
        return G.whole_lock_diff(lock(packages() + list(extra_before)), lock(packages(True) + list(extra_after)))

    def registry(self, version='1.0.0', name='fifth'):
        return dict(name=name, version=version, source=G.REGISTRY_SOURCE, checksum='b' * 64)

    def test_known_four_exact(self):
        value = self.diff()
        self.assertEqual(len(value['known_replacements']), 4)
        self.assertTrue(value['candidate_only'])
        self.assertFalse(value['release_approved'])

    def test_fifth_registry_change_is_provisional_not_rejected(self):
        value = self.diff([self.registry()], [self.registry('1.0.1')])
        self.assertEqual(len(value['changed_registry']), 10)
        self.assertEqual(value['before_package_count'], 5)
        self.assertEqual(value['after_package_count'], 5)

    def test_added_removed_registry(self):
        value = self.diff([self.registry(name='removed')], [self.registry(name='added')])
        self.assertTrue(any(r['before'] is None for r in value['changes']))
        self.assertTrue(any(r['after'] is None for r in value['changes']))

    def test_registry_edge_change_retained(self):
        old, new = self.registry(), dict(self.registry(), dependencies=['other'])
        value = self.diff([old], [new])
        row = next(row for row in value['changes'] if row['identity'][0] == 'fifth')
        self.assertNotEqual(row['before'], row['after'])

    def test_git_rev_change_rejected(self):
        old = dict(name='git-fixture', version='1.0.0', source='git+https://example.invalid/x#' + 'a' * 40)
        new = dict(old, source='git+https://example.invalid/x#' + 'b' * 40)
        with self.assertRaises(ValueError):
            self.diff([old], [new])

    def test_git_edges_change_rejected(self):
        old = dict(name='git-fixture', version='1.0.0', source='git+https://example.invalid/x#' + 'a' * 40)
        with self.assertRaises(ValueError):
            self.diff([old], [dict(old, dependencies=['changed'])])

    def test_other_registry_rejected(self):
        with self.assertRaises(ValueError):
            self.diff([], [dict(self.registry(), source='registry+https://example.invalid/index')])

    def test_known_checksum_version_missing_duplicate(self):
        for kind in ('checksum', 'version', 'missing', 'duplicate'):
            new = packages(True)
            if kind == 'checksum':
                new[0]['checksum'] = 'b' * 64
            elif kind == 'version':
                new[0]['version'] = '9.0.0'
            elif kind == 'missing':
                new.pop()
            else:
                new.append(new[0].copy())
            with self.subTest(kind=kind), self.assertRaises(ValueError):
                G.whole_lock_diff(lock(packages()), lock(new))

    def test_duplicate_edge(self):
        with self.assertRaises(ValueError):
            G.package_map(lock([dict(self.registry(), dependencies=['x', 'x'])]))

    def test_partial_invalid_lock(self):
        for case, raw in ((0, b''), (1, b'[[package]]'), (2, b'version=4\npackage = true')):
            with self.subTest(case=case), self.assertRaises((ValueError, TypeError)):
                G.package_map(raw)

    def test_official_record(self):
        row = dict(name='fifth', vers='1.0.0', cksum='a' * 64, yanked=False)
        self.assertEqual(G.official_record(json.dumps(row).encode(), 'fifth', '1.0.0', 'a' * 64), row)
        for changed in (dict(row, yanked=True), dict(row, cksum='b' * 64)):
            with self.assertRaises(ValueError):
                G.official_record(json.dumps(changed).encode(), 'fifth', '1.0.0', 'a' * 64)

    def test_sparse_cache_parsing(self):
        raw = b'\x03\x02\0etag:fixture\0' + b'1.0.0\0' + json.dumps(dict(name='fixture', vers='1.0.0')).encode() + b'\0'
        self.assertEqual(G.sparse_records(raw), [dict(name='fixture', vers='1.0.0')])
