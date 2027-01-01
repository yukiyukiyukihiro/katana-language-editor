"""SDKとresolverの固定構成、受付順、再開時の同一性を検査する。"""

import ast
import json
import os
from pathlib import Path

from .. import acceptance as A, msrv_adapter as M, msrv_files as F

BASE = Path(__file__).resolve().parents[1]


def fixed_entry_source_order_seal_precedes_audit(self):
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

def exact10_controllers_audit_prepare_freeze(self):
    # Historical name: the legacy audit/freeze contract remains exact10;
    # the resolver adds a separately pinned exact5 set.
    legacy = {'prepare.sh', 'launch.sh', 'run.sh', 'stages.sh', 'phase.sh', 'measure.py',
              'source_freeze.py', 'frame_guard.py', 'owned_control.py', 'anchor.sh'}
    resolver = {'resolver_prepare.sh', 'resolver_launch.sh', 'resolver_run.sh',
                'resolver_stages.sh', 'resolver_guard.py'}
    from ..controller import resolver_guard as R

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

def ready_identity_exact_descriptor_and_producer_continuity(self):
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
