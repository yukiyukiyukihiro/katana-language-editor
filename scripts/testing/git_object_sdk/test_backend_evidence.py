"""Finite saved-input backend units; not Rust, runtime or controller proof."""
import copy
import unittest

from . import audit_core, contract as C, evidence as E, generation as G
from . import test_audit as old


class BackendEvidenceTests(unittest.TestCase):
    def setUp(self):
        self.fixture = old.FixedSdkAuditTests('test_fixed_saved_input_control_passes_without_running_sdk')
        self.fixture.setUp()
        self.addCleanup(self.fixture.doCleanups)
        self.data = C.load_contract()

    def core(self, data=None):
        f = self.fixture
        return audit_core.validate(f.metadata, f.metadata,
                                   {E.identity(p): p for p in f.before},
                                   {E.identity(p): p for p in f.after},
                                   self.data if data is None else data, f.root,
                                   self.data['targets'][0],
                                   G.cfg_facts((f.frame / G.CFG_OUTPUT).read_text()))

    def test_new_fixed_selection_exact_backend_passes(self):
        self.assertEqual(C.ACTIVE, 'stack-v3')
        self.assertEqual(self.core(), [])
        self.assertEqual(E.registry(self.data, C.DATA_DIR), [])

    def test_only_contract_identity_and_backend_data_change(self):
        old_data = E.read_json(C.DATA_DIR / 'stack-v2.json')
        self.assertEqual({k: v for k, v in self.data.items() if k not in ('id', 'backend')},
                         {k: v for k, v in old_data.items() if k not in ('id', 'backend')})
        self.assertEqual(self.data['manifest_list'], 'manifests-v2.sha256')

    def test_wrong_backend_checksum_even_on_both_sides_rejected(self):
        for records in (self.fixture.before, self.fixture.after):
            next(p for p in records if p['name'] == 'zlib-rs')['checksum'] = '0' * 64
        with self.assertRaisesRegex(ValueError, 'unreviewed resolved zlib-rs backend'):
            self.core()

    def test_old_fixed_contract_rejects_same_new_backend(self):
        historical = E.read_json(C.DATA_DIR / 'stack-v2.json')
        with self.assertRaisesRegex(ValueError, 'unreviewed resolved zlib-rs backend'):
            self.core(historical)

    def test_only_hash_object_migration_is_allowed(self):
        self.assertEqual(self.data['allowed_package_changes'], ['gix-hash', 'gix-object'])
        f = self.fixture
        next(p for p in f.before if p['name'] == 'zlib-rs')['checksum'] = '0' * 64
        with self.assertRaisesRegex(ValueError, 'protected/non-migration package changed: zlib-rs'):
            self.core()

    def test_before_backend_downgrade_is_not_grandfathered(self):
        record = next(p for p in self.fixture.before if p['name'] == 'zlib-rs')
        record['version'] = '0.6.2'
        record['checksum'] = E.read_json(C.DATA_DIR / 'stack-v2.json')['backend']['checksum']
        for package in self.fixture.before:
            if 'dependencies' in package:
                package['dependencies'] = ['zlib-rs 0.6.2' if dep == 'zlib-rs 0.6.8' else dep
                                           for dep in package['dependencies']]
        # 集合の走査順により、backend本体か入辺のmigration違反が先に拒否される。
        with self.assertRaisesRegex(ValueError, 'protected/non-migration package changed: zlib-rs|lock edge changed outside exact SDK migration: gix-zlib'):
            self.core()

    def test_backend_extra_feature_each_rejected(self):
        features = self.fixture.node('zlib-rs')['features']
        for extra in ('lsx', '__internal-fuzz-disable-checksum', 'avx512'):
            with self.subTest(feature=extra):
                features.append(extra)
                with self.assertRaisesRegex(ValueError, 'unreviewed resolved zlib-rs backend'):
                    self.core()
                features.pop()

    def test_each_missing_backend_feature_rejected(self):
        features = self.fixture.node('zlib-rs')['features']
        for feature in list(features):
            with self.subTest(feature=feature):
                features.remove(feature)
                with self.assertRaisesRegex(ValueError, 'unreviewed resolved zlib-rs backend'):
                    self.core()
                features.append(feature)

    def test_duplicate_backend_feature_rejected(self):
        self.fixture.node('zlib-rs')['features'].append('std')
        with self.assertRaises(ValueError):
            self.core()

    def test_backend_archive_tamper_rejected(self):
        archive = self.fixture.work / 'changed.crate'
        archive.write_bytes((C.DATA_DIR / self.data['backend']['archive']).read_bytes() + b'changed')
        data = copy.deepcopy(self.data)
        data['backend']['archive'] = str(archive)
        with self.assertRaisesRegex(ValueError, 'backend archive checksum'):
            E.registry(data, C.DATA_DIR)

    def test_backend_primary_snapshot_tamper_rejected(self):
        sparse = self.fixture.work / 'changed-index.jsonl'
        sparse.write_bytes((C.DATA_DIR / self.data['backend']['sparse']).read_bytes() + b'\n')
        data = copy.deepcopy(self.data)
        data['backend']['sparse'] = str(sparse)
        with self.assertRaisesRegex(ValueError, 'backend primary index snapshot SHA'):
            E.registry(data, C.DATA_DIR)

    def test_backend_published_features_not_relaxed(self):
        data = copy.deepcopy(self.data)
        data['backend']['published_features'].pop('lsx')
        with self.assertRaisesRegex(ValueError, 'backend published feature contract changed'):
            E.registry(data, C.DATA_DIR)

    def test_backend_published_msrv_is_fixed(self):
        data = copy.deepcopy(self.data)
        data['backend']['published_msrv'] = '1.95.1'
        with self.assertRaisesRegex(ValueError, 'backend published MSRV disagreement'):
            E.registry(data, C.DATA_DIR)

    def test_new_contract_bytes_must_match_literal_pin(self):
        path = self.fixture.root / 'scripts/testing/git_object_sdk/contracts' / (C.ACTIVE + '.json')
        path.write_bytes(path.read_bytes() + b'\n')
        previous = C.DATA_DIR
        try:
            C.DATA_DIR = path.parent
            with self.assertRaisesRegex(ValueError, 'fixed contract SHA mismatch'):
                C.load_contract()
        finally:
            C.DATA_DIR = previous
