"""HOST unit data only. No E2E, ownership, Cargo, registry, or provenance claim."""

import json
import unittest
from unittest.mock import patch

from .prefixedsupport.resolver_case_inputs import prepare, scratch, create_file, lock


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


class Files(ResolverCase):
    def setUp(self):
        super().setUp()
        self.path = scratch(self, BASE)

    file = create_file


class WindowTests(Files):
    def setUp(self):
        super().setUp()
        self.root = self.path / 'repo'
        self.frame = self.path / 'frame'
        self.root.mkdir()
        self.frame.mkdir()
        self.old = self.file('before.lock', lock(packages()))
        (self.root / 'Cargo.lock').write_bytes(self.old.read_bytes())
        self.scope = G.Scope.__new__(G.Scope)
        self.scope.plan = dict(old_before=G.descriptor(self.old), frame_id='fixture')
        self.scope.binding = dict(frame_id='fixture', run_id='b' * 32, controller_sha256='c' * 64)
        self.patches = [patch.object(G, 'ROOT', self.root), patch.object(G, 'FRAME', self.frame)]
        for item in self.patches:
            item.start()
            self.addCleanup(item.stop)

    def open(self):
        G.dump(self.frame / 'lock-window-open.json', dict(role='update', frame_id='fixture', run_id='b' * 32))

    def test_before_only_no_after_contract(self):
        self.scope.verify_lock_for_current_role()
        self.assertFalse((self.frame / 'candidate.lock').exists())

    def test_before_changed_rejected(self):
        (self.root / 'Cargo.lock').write_bytes(b'changed')
        with self.assertRaises(ValueError):
            self.scope.verify_lock_for_current_role()

    def test_update_window_allows_partial_or_absent(self):
        self.open()
        (self.root / 'Cargo.lock').write_bytes(b'partial')
        self.scope.verify_lock_for_current_role()
        (self.root / 'Cargo.lock').rename(self.root / 'unit-moved-lock')
        self.scope.verify_lock_for_current_role()

    def test_closed_invalid_window_rejected(self):
        self.open()
        G.dump(self.frame / 'lock-window-closed.json', {})
        with self.assertRaises(ValueError):
            self.scope.verify_lock_for_current_role()

    def test_wrong_run_window_rejected(self):
        G.dump(self.frame / 'lock-window-open.json', dict(role='update', frame_id='fixture', run_id='wrong'))
        with self.assertRaises(ValueError):
            self.scope.verify_lock_for_current_role()

    def candidate(self):
        path = self.root / 'Cargo.lock'
        path.write_bytes(lock(packages(True)))
        self.after = self.file('candidate.lock', path.read_bytes())
        diff = G.dump(self.frame / 'lock-diff.json', G.whole_lock_diff(self.old.read_bytes(), path.read_bytes()))
        G.dump(self.frame / 'updated-lock.json', dict(schema='kle-dependency-resolver-lock-candidate-v1',
            **self.scope.binding, before=G.descriptor(self.old), after=G.descriptor(self.after),
            actual_root_stat=G.lock_stat(path), lock_diff=diff, update_process={},
            candidate_only=True, semantic_contract_satisfied=False, release_approved=False))

    def test_fetch_metadata_lock_immutable(self):
        self.candidate()
        self.scope.verify_lock_for_current_role()
        (self.root / 'Cargo.lock').write_bytes(b'new data')
        with self.assertRaises(ValueError):
            self.scope.verify_lock_for_current_role()

    def test_identical_bytes_different_inode_rejected(self):
        self.candidate()
        path = self.root / 'Cargo.lock'
        replacement = self.file('new-lock', path.read_bytes())
        replacement.replace(path)
        with self.assertRaises(ValueError):
            self.scope.verify_lock_for_current_role()

    def test_source_set_deleted_type_added(self):
        source = self.root / 'manifest.toml'
        source.write_bytes(b'unit-data')
        def listing(*args):
            return b'' if '--deleted' in args else b'manifest.toml\0'
        with patch.object(G, 'git_raw', side_effect=listing):
            before = G.source_universe()
            source.write_bytes(b'new-unit-data')
            self.assertNotEqual(before, G.source_universe())
            source.rename(self.root / 'moved.toml')
            source.mkdir()
            with self.assertRaises(ValueError):
                G.source_universe()
        with patch.object(G, 'git_raw', return_value=b'../escape\0'), self.assertRaises(ValueError):
            G.source_universe()

    def test_config_created_rejected(self):
        cfg = self.path / 'config.toml'
        with patch.object(G, 'config_paths', return_value=[cfg]):
            self.assertEqual(G.absent_configs(), [dict(path=str(cfg), state='absent')])
            cfg.write_bytes(b'unit-data')
            with self.assertRaises(ValueError):
                G.absent_configs()
