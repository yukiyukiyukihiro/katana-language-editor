"""Finite unit ordering contracts plus real local Git and own tiny child.

Order probes isolate orchestration with unit doubles, not end-to-end evidence.
Git/closure and own process probes execute their real implementations.
"""
import ast
from copy import deepcopy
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

from .prefixedsupport.normal_entry_fixtures import module_fixture


def setUpModule():
    global RUN, TINY_PROCESS
    fixture = module_fixture(__file__, tiny_child=True)
    RUN, TINY_PROCESS = fixture.run, fixture.tiny_process


BASE = Path(__file__).resolve().parent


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
        verified = V.revalidate_and_source_map(fixture.frame, fixture.metadata, fixture.lock)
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
            V.revalidate_and_source_map(fixture.frame, fixture.metadata, fixture.lock)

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
                    V.revalidate_and_source_map(fixture.frame, fixture.metadata, fixture.lock)
            finally:
                path.write_bytes(old)

    def test_real_collector_original_deadline_expires_no_success(self):
        fixture = self.git_fixture()
        with self.assertRaises(C.Pending) as rejected:
            C.collect_and_source_map(fixture.frame, fixture.metadata, fixture.lock, time.monotonic_ns() - 1)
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

    def order_probe(self, failure=None):
        frame = self.path / 'frame'
        frame.mkdir()
        events = []
        source = self.path / 'local'
        source.write_bytes(b'fixed source')
        local = F.inventory([source])
        identity = {'frame_id': 'finite-f', 'run_id': 'finite-r', 'controller_sha256': 'a' * 64}
        deadline = time.monotonic_ns() + 10 ** 9
        F.dump(frame / 'metadata.json', {})
        F.write(frame / 'after.toml', b'')
        def preflight(_):
            events.append('preflight')
            if failure == 'preflight':
                raise ValueError('unit preflight rejection')
            return object(), dict(local)
        class Resource:
            def __init__(inner, frame, bound, *, checkpoint_directory):
                inner.directory = frame / checkpoint_directory
                inner.directory.mkdir()
            def resource_checkpoint(inner, phase, frame, bound):
                events.append(phase)
                if failure == phase:
                    raise ValueError('unit resource rejection')
                return {'deadline_ns': deadline}
        def collect(frame, metadata, lock, authenticated_deadline):
            events.append('collect')
            self.assertEqual(authenticated_deadline, deadline)
            self.assertFalse((frame / 'msrv-source-seal.json').exists())
            if failure == 'collect':
                raise ValueError('unit collection rejection')
            if failure == 'source-change':
                source.write_bytes(b'changed')
            return {'collected': 'b' * 64}
        def verify(frame, authenticated_deadline):
            events.append('full-pure')
            if failure == 'full-pure':
                raise ValueError('unit full pure rejection')
            return {'collected': ('c' if failure == 'map-mismatch' else 'b') * 64}
        self.events = events
        with patch.object(A, 'check_preflight', preflight), patch.object(A, 'bootstrap_identity', return_value=identity), \
             patch.object(A, 'input_map', return_value={}), patch.object(A.K, 'load_contract', return_value={}), \
             patch.object(A, 'ready_identity', return_value={}), \
             patch.object(M, 'FixedAdapter', Resource), patch.object(C, 'collect_and_source_map', collect), \
             patch.object(A, 'complete_git_sources', verify), patch.object(A, 'bootstrap_files', return_value={}):
            return A.bootstrap_collect(frame)

    def test_unit_order_no_initial_git_proof_required(self):
        self.order_probe()
        self.assertEqual(self.events, ['preflight', 'before-collect', 'collect', 'preflight', 'after-collect', 'full-pure'])

    def test_unit_preflight_rejection_never_collects(self):
        with self.assertRaises(ValueError):
            self.order_probe('preflight')
        self.assertNotIn('collect', self.events)

    def test_unit_resource_rejection_never_collects(self):
        with self.assertRaises(ValueError):
            self.order_probe('before-collect')
        self.assertNotIn('collect', self.events)

    def test_unit_collector_failure_never_pure_or_seals(self):
        with self.assertRaises(ValueError):
            self.order_probe('collect')
        self.assertNotIn('full-pure', self.events)

    def test_unit_source_change_rejected_before_pure(self):
        with self.assertRaises(ValueError):
            self.order_probe('source-change')
        self.assertNotIn('full-pure', self.events)

    def test_unit_post_resource_failure_never_pure(self):
        with self.assertRaises(ValueError):
            self.order_probe('after-collect')
        self.assertNotIn('full-pure', self.events)

    def test_unit_full_pure_rejection_never_seals(self):
        with self.assertRaises(ValueError):
            self.order_probe('full-pure')
        self.assertFalse((self.path / 'frame/msrv-source-seal.json').exists())

    def test_unit_primitive_or_partial_map_rejected(self):
        with self.assertRaisesRegex(ValueError, 'full pure reverify map'):
            self.order_probe('map-mismatch')

    def test_fixed_entry_source_order_seal_precedes_audit(self):
        tree = ast.parse(Path(A.__file__).read_text())
        functions = {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}
        source = __import__('inspect').getsource(A.run)
        self.assertLess(source.index('bootstrap_collect('), source.index('F.dump(frame / "msrv-source-seal.json"'))
        self.assertLess(source.index('check_frame(frame)'), source.index('raw = run_raw('))
        check = __import__('inspect').getsource(A.check_frame)
        self.assertIn('complete_git_sources(frame)', check)
        self.assertNotIn('source_map(', check)
        preflight = __import__('inspect').getsource(A.check_preflight)
        self.assertNotIn('msrv_git', preflight)
        self.assertIn('check_preflight', functions)

    def test_exact10_controllers_audit_prepare_freeze(self):
        # Historical name: the legacy audit/freeze contract remains exact10;
        # the resolver adds a separately pinned exact5 set.
        legacy = {'prepare.sh', 'launch.sh', 'run.sh', 'stages.sh', 'phase.sh', 'measure.py',
                  'source_freeze.py', 'frame_guard.py', 'owned_control.py', 'anchor.sh'}
        resolver = {'resolver_prepare.sh', 'resolver_launch.sh', 'resolver_run.sh',
                    'resolver_stages.sh', 'resolver_guard.py'}
        from .controller import resolver_guard as R

        self.assertEqual(set(A.A.CONTROLLERS), legacy)
        self.assertEqual(set(R.OLD_CONTROLLERS), legacy)
        self.assertEqual(set(R.NEW_CONTROLLERS), resolver)
        self.assertEqual(tuple(R.CONTROLLERS), tuple(R.OLD_CONTROLLERS) + tuple(R.NEW_CONTROLLERS))

        actual = {p.name for p in (BASE / 'controller').iterdir()}
        expected = legacy | resolver
        self.assertEqual(actual, expected,
                         f'missing={sorted(expected - actual)} unexpected={sorted(actual - expected)}')

        legacy_prepare = (BASE / 'controller/prepare.sh').read_text()
        for name in legacy:
            self.assertIn(name, legacy_prepare)
        resolver_prepare = (BASE / 'controller/resolver_prepare.sh').read_text()
        self.assertIn('resolver_guard.py', resolver_prepare)
        self.assertIn('A.CONTROLLERS', __import__('inspect').getsource(A.input_map))

    def test_real_full_verifier_deadline_mismatch_rejected(self):
        fixture = self.git_fixture()
        deadline = time.monotonic_ns() + 10 ** 9
        C.collect_and_source_map(fixture.frame, fixture.metadata, fixture.lock, deadline)
        F.dump(fixture.frame / 'metadata.json', fixture.metadata)
        source = fixture.package['source']
        F.write(fixture.frame / 'after.toml',
                ('[[package]]\nname="tiny"\nversion="1.0.0"\nsource="' + source + '"\n').encode())
        from scripts.testing.git_object_sdk.test_collector_raw_binding import bootstrap
        bootstrap(fixture.frame, deadline)
        self.assertTrue(A.complete_git_sources(fixture.frame, deadline))
        with self.assertRaisesRegex(ValueError, 'deadline differs'):
            A.complete_git_sources(fixture.frame, deadline + 1)

    def test_ready_identity_exact_descriptor_and_producer_continuity(self):
        frame = self.path / 'frame'
        (frame / 'bootstrap-checkpoints').mkdir(parents=True)
        (self.path / 'resource-receipts').mkdir()
        identity = {'watcher_pid': 41, 'timeout_pid': 42, 'owned_pgid': 42,
                    'process_identities': {'41': {'uid': os.getuid()}}, 'deadline_ns': 12345}
        resource = F.dump(self.path / 'resource.json', identity)
        F.dump(self.path / 'resource-receipts/ready.json', resource)
        startup = self.path / 'startup-ready-receipt.json'
        F.dump(startup, {'resource_receipt': resource})
        self.assertEqual(A.ready_identity(frame), identity)
        process = F.dump(self.path / 'ps.json', {'finished_ns': 901, 'finished_monotonic_ns': 902})
        F.dump(frame / 'bootstrap-checkpoints/1.json', {'observed': {
            'resource_receipt': resource, 'process_snapshot': process}})
        adapter = M.FixedAdapter(frame, {})
        F.dump(frame / 'msrv-source-seal.json', {'files': F.inventory([
            startup, frame / 'bootstrap-checkpoints/1.json'])})
        A.resume_resource(adapter, frame)
        self.assertEqual(adapter.identity, identity)
        self.assertEqual((adapter.last_wall, adapter.last_mono), (901, 902))
        (frame / 'msrv-source-seal.json').rename(frame / 'retired-source-seal.json')
        alternate = F.dump(self.path / 'alternate.json', {**identity, 'watcher_pid': 99})
        startup.write_text(json.dumps({'resource_receipt': alternate}))
        with self.assertRaisesRegex(ValueError, 'atomic ready differs'):
            A.ready_identity(frame)

    def test_unit_run_real_seal_binding_exists_before_audit(self):
        frame = self.path / 'frame'
        frame.mkdir()
        source = self.path / 'source'
        source.write_bytes(b'fixed')
        local = F.inventory([source])
        F.write(self.path / 'source-paths.sorted.nul', b'source\0')
        F.write(self.path / 'source.sha256', b'fixed native raw')
        F.dump(self.path / 'generated-output-seal.json', {})
        F.dump(frame / 'generation.json', {'frame_id': 'f', 'run_id': 'r'})
        F.dump(frame / 'freeze.json', {'controller_files': {}})
        F.dump(frame / 'sdk-pin-selection.json', {})
        events = []
        class StopAtAudit(Exception):
            pass
        def audit(frame, bound):
            self.assertTrue((frame / 'msrv-source-seal.json').is_file())
            self.assertEqual(bound['source_seal_sha256'], F.sha(frame / 'msrv-source-seal.json'))
            events.append('audit-after-seal')
            raise StopAtAudit()
        with patch.object(A, 'bootstrap_collect', return_value=(None, local)), \
             patch.object(A, 'check_frame', return_value=(None, local)), \
             patch.object(A, 'input_map', return_value={}), patch.object(A.K, 'load_contract', return_value={}), \
             patch.object(A, 'run_raw', audit):
            with self.assertRaises(StopAtAudit):
                A.run(frame)
        self.assertEqual(events, ['audit-after-seal'])
