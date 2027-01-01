"""HOST unit data only. No E2E, ownership, Cargo, registry, or provenance claim."""

import io
import json
import os
import types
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


class CollectionUnitDataTests(Files):
    """Execute collect's Python control flow with explicit unit-data process records."""
    def setUp(self):
        super().setUp()
        self.root, self.frame = self.path / 'repo', self.path / 'frame'
        self.root.mkdir()
        self.frame.mkdir()
        (self.frame / 'guard-checkpoints').mkdir()
        old = self.file('before.lock', lock(packages()))
        (self.root / 'Cargo.lock').write_bytes(old.read_bytes())
        self.scope = G.Scope.__new__(G.Scope)
        self.scope.plan = dict(old_before=G.descriptor(old), frame_id='unit-collection')
        self.scope.binding = dict(frame_id='unit-collection', run_id='d' * 32, controller_sha256='e' * 64)
        G.dump(self.frame / 'resolver-consumed.json', dict(run_id=self.scope.binding['run_id'],
                                                        unit_data_only=True))
        G.dump(self.frame / 'resolver-freeze.json', dict(unit_data_only=True))
        G.dump(self.frame / 'resolver-plan.json', dict(unit_data_only=True))
        self.scope.frame = self.frame
        self.scope.verify_sources_configs_plan = lambda: None
        self.calls = []
        self.exit_for_update = 0
        scope = self.scope
        class UnitAdapter:
            def __init__(self, passed):
                if passed is not scope:
                    raise AssertionError('unexpected scope')
            def checkpoint(self, phase, frame, binding):
                scope.verify_lock_for_current_role()
        self.adapter = types.SimpleNamespace(ResolverResourceAdapter=UnitAdapter)
        self.io = types.SimpleNamespace(_capture_process=lambda *args: self.fixture.bridge(self, *args))
        for item in (patch.object(G, 'ROOT', self.root), patch.object(G, 'FRAME', self.frame),
                     patch.object(G, 'Scope', return_value=scope),
                     patch.object(G, 'import_adapter', return_value=(self.adapter, self.io)),
                     patch.object(G, 'source_universe', return_value={}),
                     patch.object(G, 'registry_closure', return_value=[]),
                     patch.object(G, 'changed_registry_records', return_value=[])):
            item.start()
            self.addCleanup(item.stop)

    def unit_process_data(self, argv, env, cwd, destination, checkpoint):
        role = next(name for name, fixed in G.fixed_commands().items() if argv == fixed)
        self.calls.append(role)
        checkpoint('before-spawn')
        checkpoint('spawned')
        if role == 'update':
            (self.root / 'Cargo.lock').write_bytes(lock(packages(True)))
        if role.endswith('version'):
            raw = ('release: 1.99.1\nhost: ' + G.TRIPLE + '\n').encode()
        elif role.startswith('metadata-'):
            raw = b'{"version":1,"packages":[],"resolve":{}}'
        else:
            raw = b'UNIT DATA, NOT REAL CARGO OUTPUT'
        stdout = G.write(destination / 'stdout.raw', raw)
        stderr = G.write(destination / 'stderr.raw', b'')
        now = G.time.time_ns()
        value = dict(argv=argv, env=env, cwd=str(cwd), pid=999, pgid=os.getpgrp(),
                     exit_code=self.exit_for_update if role == 'update' else 0, completed=True,
                     started_ns=now, finished_ns=now, stdout=stdout, stderr=stderr)
        G.dump(destination / 'process.json', value)
        checkpoint('after-reap')
        return value

    def test_callable_collect_fixed_six_and_provisional_only(self):
        G.collect()
        self.assertEqual(self.calls, list(G.ROLES))
        value = G.load(self.frame / 'resolver-receipt.json')
        self.assertTrue(value['candidate_only'])
        self.assertFalse(value['semantic_contract_satisfied'])
        self.assertFalse(value['release_approved'])
        self.assertTrue((self.frame / 'lock-window-closed.json').is_file())
        self.assertEqual(G.read(self.frame / 'candidate.lock'), lock(packages(True)))

    def test_nonzero_update_stops_before_fetch(self):
        self.exit_for_update = 17
        with self.assertRaises(ValueError):
            G.collect()
        self.assertEqual(self.calls, list(G.ROLES[:3]))
        self.assertFalse((self.frame / 'resolver-receipt.json').exists())
        self.assertFalse((self.frame / 'updated-lock.json').exists())

    def test_exclusive_no_retry_same_frame(self):
        G.collect()
        with self.assertRaises(FileExistsError):
            G.collect()
