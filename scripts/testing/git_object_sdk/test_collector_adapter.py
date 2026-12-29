"""Finite unit ordering contracts plus real local Git and own tiny child.

Order probes isolate orchestration with unit doubles, not end-to-end evidence.
Git/closure and own process probes execute their real implementations.
"""
import os
import json
from pathlib import Path
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

from . import acceptance as A, msrv_adapter as M, msrv_files as F
from . import msrv_git as G, msrv_git_collect as C, msrv_git_verify as V
from . import msrv_capture_io as IO
from . import test_git_v2 as GitFixtures

from .prefixedsupport import collector_entry_checks as checks, collector_order_probe as probe
from .prefixedsupport.normal_entry_fixtures import module_fixture


def setUpModule():
    global RUN, TINY_PROCESS
    fixture = module_fixture(__file__, tiny_child=True)
    RUN, TINY_PROCESS = fixture.run, fixture.tiny_process


class Integration(unittest.TestCase):
    def setUp(self):
        self.path = Path(tempfile.mkdtemp(dir=RUN / 'scratch', prefix=self._testMethodName + '-'))

    def git_fixture(self):
        fixture = GitFixtures.GitV2('test_production_fixed_entry_and_independent_verifier')
        fixture.path = self.path
        fixture.fixture()
        return fixture

    def test_real_local_git_full_reverify_map_exact_and_pure(self):
        fixture = self.git_fixture()
        self.assertFalse((fixture.frame / 'git-source-proof.json').exists())
        collected = fixture.collect()
        calls = []
        def observer(event, args):
            if event == 'subprocess.Popen':
                calls.append(args[1])
        sys.addaudithook(observer)
        verified = fixture.verify_complete()
        self.assertEqual(calls, [])
        self.assertEqual(collected, verified)
        self.assertIn(str(fixture.frame / 'git-collector-receipt.json'), verified)
        self.assertTrue(any('/commands/' in p and p.endswith('/command.json') for p in verified))
        self.assertTrue(any('/views/' in p and p.endswith('/config') for p in verified))
        self.assertIn(str(fixture.frame / 'git-source-admin.json'), verified)
        self.assertNotEqual(G.source_map(fixture.frame, fixture.metadata, fixture.lock), verified)

    def test_real_missing_receipt_not_primitive_success(self):
        fixture = self.git_fixture()
        fixture.collect()
        (fixture.frame / 'git-collector-receipt.json').rename(self.path / 'removed-receipt.json')
        self.assertTrue(G.source_map(fixture.frame, fixture.metadata, fixture.lock))
        with self.assertRaises(FileNotFoundError):
            fixture.verify_complete()

    def test_real_command_raw_view_admin_tamper_rejected(self):
        fixture = self.git_fixture()
        fixture.collect()
        paths = {'admin-json': 'git-source-admin.json',
                 'command-json': 'git-object-proof/commands/1/command.json',
                 'command-stdout': 'git-object-proof/commands/1/stdout',
                 'view-config': 'git-object-proof/views/1/config'}
        for case_id in ('admin-json', 'command-json', 'command-stdout', 'view-config'):
            path = fixture.frame / paths[case_id]
            old = path.read_bytes()
            try:
                path.write_bytes(old + b'altered')
                with self.subTest(case_id=case_id), self.assertRaises((ValueError, KeyError)):
                    fixture.verify_complete()
            finally:
                path.write_bytes(old)

    def test_real_collector_original_deadline_expires_no_success(self):
        fixture = self.git_fixture()
        with self.assertRaises(C.Pending) as rejected:
            fixture.collect(time.monotonic_ns() - 1)
        self.assertEqual(rejected.exception.kind, 'deadline')
        self.assertFalse((fixture.frame / 'git-collector-receipt.json').exists())
        self.assertFalse((fixture.frame / 'git-object-proof').exists())

    def test_real_tiny_process_group_raw_exit_reap(self):
        phases = []
        observed = IO._capture_process([sys.executable, '-B', str(TINY_PROCESS), str(self.path)],
            dict(os.environ), self.path, self.path, phases.append)
        self.assertEqual(phases, ['before-spawn', 'spawned', 'after-reap'])
        self.assertEqual(observed['exit_code'], 0)
        self.assertEqual(observed['pgid'], os.getpgrp())
        self.assertEqual(F.receipt(observed['stdout']), b'tiny\x00stdout\xff\n')
        self.assertEqual(F.receipt(observed['stderr']), b'tiny stderr\n')
        pid, ppid, pgid, uid = map(int, (self.path / 'identity.txt').read_text().split())
        self.assertEqual((pid, ppid, pgid, uid), (observed['pid'], os.getpid(), os.getpgrp(), os.getuid()))
        with self.assertRaises(ProcessLookupError):
            os.getpgid(pid)

    def test_bootstrap_and_producer_directories_disjoint(self):
        first = M.FixedAdapter(self.path, {}, checkpoint_directory='bootstrap-checkpoints')
        later = M.FixedAdapter(self.path, {})
        self.assertNotEqual(first.directory, later.directory)
        with self.assertRaises(FileExistsError):
            M.FixedAdapter(self.path, {}, checkpoint_directory='bootstrap-checkpoints')
        with self.assertRaises(ValueError):
            M.FixedAdapter(self.path, {}, checkpoint_directory='../escape')

    def test_bootstrap_closure_rejects_partial_order_and_tamper(self):
        frame = self.path / 'frame'
        directory = frame / 'bootstrap-checkpoints'
        directory.mkdir(parents=True)
        raw = F.write(self.path / 'ps.raw', b'own tiny process sample')
        F.dump(self.path / 'startup-ready-receipt.json', {'process_snapshot': raw})
        first = {'phase': 'before-collect', 'source_state': 'incomplete-preflight', 'observed': {'raw': raw}}
        F.dump(directory / '0.json', first)
        with self.assertRaises(FileNotFoundError):
            A.bootstrap_files(frame)
        second = {**first, 'phase': 'after-collect'}
        path = directory / '1.json'
        F.dump(path, second)
        self.assertIn(raw['path'], A.bootstrap_files(frame))
        path.write_text(json.dumps({**second, 'phase': 'before-collect'}))
        with self.assertRaisesRegex(ValueError, 'phase/order'):
            A.bootstrap_files(frame)
        path.write_text(json.dumps(second))
        Path(raw['path']).write_bytes(b'changed')
        with self.assertRaises(ValueError):
            A.bootstrap_files(frame)

    def test_unit_order_no_initial_git_proof_required(self):
        probe.order_probe(self)
        self.assertEqual(self.events, ['preflight', 'before-collect', 'collect', 'preflight', 'after-collect', 'full-pure'])

    def test_unit_preflight_rejection_never_collects(self):
        with self.assertRaises(ValueError):
            probe.order_probe(self, 'preflight')
        self.assertNotIn('collect', self.events)

    def test_unit_resource_rejection_never_collects(self):
        with self.assertRaises(ValueError):
            probe.order_probe(self, 'before-collect')
        self.assertNotIn('collect', self.events)

    def test_unit_collector_failure_never_pure_or_seals(self):
        with self.assertRaises(ValueError):
            probe.order_probe(self, 'collect')
        self.assertNotIn('full-pure', self.events)

    def test_unit_source_change_rejected_before_pure(self):
        with self.assertRaises(ValueError):
            probe.order_probe(self, 'source-change')
        self.assertNotIn('full-pure', self.events)

    def test_unit_post_resource_failure_never_pure(self):
        with self.assertRaises(ValueError):
            probe.order_probe(self, 'after-collect')
        self.assertNotIn('full-pure', self.events)

    def test_unit_full_pure_rejection_never_seals(self):
        with self.assertRaises(ValueError):
            probe.order_probe(self, 'full-pure')
        self.assertFalse((self.path / 'frame/msrv-source-seal.json').exists())

    def test_unit_primitive_or_partial_map_rejected(self):
        with self.assertRaisesRegex(ValueError, 'full pure reverify map'):
            probe.order_probe(self, 'map-mismatch')

    def test_fixed_entry_source_order_seal_precedes_audit(self):
        checks.fixed_entry_source_order_seal_precedes_audit(self)

    def test_exact10_controllers_audit_prepare_freeze(self):
        checks.exact10_controllers_audit_prepare_freeze(self)

    def test_real_full_verifier_deadline_mismatch_rejected(self):
        fixture = self.git_fixture()
        deadline = time.monotonic_ns() + 10 ** 9
        fixture.collect(deadline)
        F.dump(fixture.frame / 'metadata.json', fixture.metadata)
        source = fixture.package['source']
        F.write(fixture.frame / 'after.toml',
                ('[[package]]\nname="tiny"\nversion="1.0.0"\nsource="' + source + '"\n').encode())
        from scripts.testing.git_object_sdk.test_collector_raw_binding import bootstrap
        bootstrap(fixture.frame, deadline)
        with patch.object(V, 'revalidate_and_source_map', fixture.complete_verifier()):
            self.assertTrue(A.complete_git_sources(fixture.frame, deadline))
            with self.assertRaisesRegex(ValueError, 'deadline differs'):
                A.complete_git_sources(fixture.frame, deadline + 1)

    def test_ready_identity_exact_descriptor_and_producer_continuity(self):
        checks.ready_identity_exact_descriptor_and_producer_continuity(self)

    def test_unit_run_real_seal_binding_exists_before_audit(self):
        probe.seal_before_audit(self)
