"""C1 deterministic unit races and real-file races, not live watcher E2E."""
from contextlib import contextmanager
from copy import deepcopy
import hashlib
import json
import os
from pathlib import Path
import tempfile
import time
import types
import unittest
from unittest.mock import patch

from . import acceptance as A, msrv_files as F, msrv_adapter as M
from . import msrv_git_verify as V
from . import test_git_v2 as GitFixtures

from .prefixedsupport.normal_entry_fixtures import module_fixture


def setUpModule():
    global RUN
    RUN = module_fixture(__file__).run


def bootstrap(frame, deadline):
    output = frame.parent
    resources = output / 'resource-receipts'
    resources.mkdir(exist_ok=True)
    (frame / 'bootstrap-checkpoints').mkdir(exist_ok=True)
    token = f'{deadline // M.NS}.{deadline % M.NS:09d}'
    dd = F.write(output / 'deadline.stdout', (token + '\n').encode())
    identity = {'watcher_pid': 41, 'timeout_pid': 42, 'owned_pgid': 42,
                'process_identities': {'41': {'uid': os.getuid()}}, 'deadline_ns': deadline}
    resource = F.dump(resources / 'original.json', {**identity, 'deadline': dd, 'deadline_token': token})
    F.dump(resources / 'ready.json', resource)
    F.dump(resources / 'index.json', resource)
    process = F.dump(output / 'process.json', {'finished_ns': 901, 'finished_monotonic_ns': 902})
    startup = F.dump(output / 'startup-ready-receipt.json', {'resource_receipt': resource, 'process_snapshot': process})
    for index, phase in ((0, 'before-collect'), (1, 'after-collect')):
        F.dump(frame / 'bootstrap-checkpoints' / f'{index}.json', {
            'phase': phase, 'source_state': 'incomplete-preflight', 'observed': {
                'resource_receipt': resource, 'process_snapshot': process, 'deadline_ns': deadline}})
    paths = [Path(startup['path']), *list((frame / 'bootstrap-checkpoints').glob('*.json'))]
    files = F.inventory(paths)
    for path in paths:
        F.merge(files, F.closure(F.load(path), within=output))
    F.dump(frame / 'msrv-source-seal.json', {'files': files})
    return resource, process, identity


class RawBinding(unittest.TestCase):
    def test_resume_missing_seal_rejects_unsealed_records(self):
        frame, resource, process, identity, collector = self.fixture('resume-no-seal')
        (frame / 'msrv-source-seal.json').rename(frame / 'retired-seal.json')
        with self.assertRaises(FileNotFoundError):
            A.resume_resource(types.SimpleNamespace(), frame)

    def test_resume_missing_checkpoint_or_startup_entry_rejects(self):
        for case_id in ('checkpoint', 'startup'):
            with self.subTest(case_id=case_id):
                frame, resource, process, identity, collector = self.fixture('resume-entry-' + case_id)
                seal = frame / 'msrv-source-seal.json'
                value = F.load(seal)
                path = frame / 'bootstrap-checkpoints/1.json' if case_id == 'checkpoint' else frame.parent / 'startup-ready-receipt.json'
                del value['files'][str(path)]
                seal.write_text(json.dumps(value))
                with self.assertRaises(KeyError):
                    A.resume_resource(types.SimpleNamespace(), frame)

    def test_resume_invalid_files_map_rejects(self):
        frame, resource, process, identity, collector = self.fixture('resume-invalid-files')
        (frame / 'msrv-source-seal.json').write_text('{"files":null}')
        with self.assertRaisesRegex(ValueError, 'source seal files missing'):
            A.resume_resource(types.SimpleNamespace(), frame)

    def test_resume_snapshot_retirement_uses_one_map_for_both_records(self):
        frame, resource, process, identity, collector = self.fixture('resume-snapshot')
        seal, retired = frame / 'msrv-source-seal.json', frame / 'retired-seal.json'
        original_load, original_record = F.load, A.bootstrap_record
        snapshots, maps = [], []
        def load(path):
            if Path(path) != seal:
                if Path(path) in (frame / 'bootstrap-checkpoints/1.json', frame.parent / 'startup-ready-receipt.json'):
                    self.fail('resume downgraded to live bootstrap path')
                return original_load(path)
            value = original_load(path)
            snapshots.append(value)
            seal.rename(retired)
            return value
        def record(frame, path, *, sealed_files=None):
            maps.append(sealed_files)
            self.assertIs(sealed_files, snapshots[0]['files'])
            return original_record(frame, path, sealed_files=sealed_files)
        adapter = types.SimpleNamespace()
        try:
            with patch.object(F, 'load', load), patch.object(A, 'bootstrap_record', record):
                A.resume_resource(adapter, frame)
            self.assertEqual(len(snapshots), 1)
            self.assertEqual(len(maps), 2)
            self.assertIs(maps[0], maps[1])
            self.assertEqual(adapter.identity, identity)
            self.assertEqual((adapter.last_wall, adapter.last_mono), (901, 902))
        finally:
            if retired.exists():
                retired.rename(seal)

    def test_resume_realfile_process_descriptor_only_aba_rejects(self):
        for case_id in ('before-resume', 'after-snapshot'):
            with self.subTest(case_id=case_id):
                frame, resource, process, identity, collector = self.fixture('resume-aba-' + case_id)
                seal, retired = frame / 'msrv-source-seal.json', frame / 'retired-seal.json'
                path = frame / 'bootstrap-checkpoints/1.json'
                raw, seal_raw = path.read_bytes(), seal.read_bytes()
                value = F.decode(raw)
                replacement = deepcopy(value)
                b_process = F.dump(frame.parent / 'B-process.json', {'finished_ns': 1, 'finished_monotonic_ns': 2})
                replacement['observed']['process_snapshot'] = b_process
                changed = json.dumps(replacement, sort_keys=True).encode()
                self.assertEqual(replacement['observed']['resource_receipt'], value['observed']['resource_receipt'])
                control = deepcopy(replacement)
                control['observed']['process_snapshot'] = value['observed']['process_snapshot']
                self.assertEqual(control, value)
                self.assertEqual(A.resource_identity(F.receipt_json(resource)), identity)
                self.assertEqual(F.receipt_json(b_process), {'finished_ns': 1, 'finished_monotonic_ns': 2})
                (frame.parent / 'checkpoint.A.raw').write_bytes(raw)
                (frame.parent / 'checkpoint.B.raw').write_bytes(changed)
                state = {'injected': 0, 'rejected': 0, 'restored': 0, 'seal_snapshots': 0}
                original_load = F.load
                def inject():
                    seal.rename(retired)
                    spare = path.with_name('B-checkpoint.json')
                    spare.write_bytes(changed)
                    os.replace(spare, path)
                    state['injected'] += 1
                def load(target):
                    result = original_load(target)
                    if Path(target) == seal:
                        state['seal_snapshots'] += 1
                        inject()
                    return result
                adapter = types.SimpleNamespace()
                try:
                    if case_id == 'before-resume':
                        inject()
                    with patch.object(F, 'load', load):
                        with self.assertRaises((FileNotFoundError, ValueError)):
                            A.resume_resource(adapter, frame)
                    state['rejected'] += 1
                    self.assertFalse(hasattr(adapter, 'last_mono'))
                    self.assertFalse(hasattr(adapter, 'last_wall'))
                    self.assertEqual(path.read_bytes(), changed)
                finally:
                    spare = path.with_name('A-checkpoint.json')
                    spare.write_bytes(raw)
                    os.replace(spare, path)
                    if retired.exists():
                        retired.rename(seal)
                    state['restored'] += 1
                    with (frame.parent / 'process-descriptor.resume-aba.json').open('x') as stream:
                        json.dump({'case_id': case_id, **state, 'path': str(path),
                            'A_sha256': hashlib.sha256(raw).hexdigest(), 'B_sha256': hashlib.sha256(changed).hexdigest(),
                            'final_sha256': F.sha(path), 'resource_descriptor_unchanged': True,
                            'A_process': process, 'B_process': b_process, 'seal_path': str(seal),
                            'seal_sha256': hashlib.sha256(seal_raw).hexdigest()}, stream, sort_keys=True, indent=2)
                self.assertEqual(state['injected'], 1)
                self.assertEqual(state['rejected'], 1)
                self.assertEqual(state['restored'], 1)
                self.assertEqual(state['seal_snapshots'], 0 if case_id == 'before-resume' else 1)
                self.assertEqual(path.read_bytes(), raw)
                self.assertEqual(seal.read_bytes(), seal_raw)

    def test_initial_unsealed_bootstrap_is_separate_phase(self):
        frame, resource, process, identity, collector = self.fixture('initial-unsealed')
        (frame / 'msrv-source-seal.json').rename(frame / 'not-yet-source-seal.json')
        self.assertEqual(A.ready_identity(frame, sealed_files=None), identity)
        self.assertEqual(A.bootstrap_deadline(frame, require_seal=False), identity['deadline_ns'])
        with self.assertRaises(FileNotFoundError):
            A.resume_resource(types.SimpleNamespace(), frame)

    def setUp(self):
        self.path = Path(tempfile.mkdtemp(dir=RUN / 'scratch', prefix=self._testMethodName + '-'))

    def fixture(self, name):
        path = self.path / name
        path.mkdir()
        frame = path / 'frame'
        frame.mkdir()
        resource, process, identity = bootstrap(frame, time.monotonic_ns() + M.NS)
        collector = F.dump(frame / 'git-collector-receipt.json', {'deadline_ns': identity['deadline_ns']})
        F.dump(frame / 'metadata.json', {})
        F.write(frame / 'after.toml', b'')
        return frame, resource, process, identity, collector

    @contextmanager
    def race(self, descriptor, replacement, realfile, label, when=None):
        path = Path(descriptor['path'])
        raw = F.receipt(descriptor)
        changed = json.dumps(replacement, sort_keys=True).encode()
        original_receipt, original_decode, original_load = F.receipt, F.decode, F.load
        state = {'injected': 0, 'consumed': 0, 'restored': 0}
        a_file, b_file = path.parent / (label + '.A.raw'), path.parent / (label + '.B.raw')
        a_file.write_bytes(raw)
        b_file.write_bytes(changed)
        def receipt(value):
            result = original_receipt(value)
            if (value == descriptor and state['injected'] == 0
                    and (when is None or when())):
                state['injected'] += 1
                if realfile:
                    spare = path.with_name(path.name + '.replacement')
                    spare.write_bytes(changed)
                    os.replace(spare, path)
            return result
        def decode(value):
            if value == raw and state['injected'] and state['restored'] == 0:
                if realfile:
                    self.assertEqual(path.read_bytes(), changed)
                state['consumed'] += 1
                result = original_decode(value)
                if realfile:
                    spare = path.with_name(path.name + '.restore')
                    spare.write_bytes(raw)
                    os.replace(spare, path)
                state['restored'] += 1
                return result
            return original_decode(value)
        def load(value):
            if Path(value) == path and state['injected']:
                return original_decode(changed)
            return original_load(value)
        try:
            with patch.object(F, 'receipt', receipt), patch.object(F, 'decode', decode), patch.object(F, 'load', load):
                yield state
            self.assertEqual(state, {'injected': 1, 'consumed': 1, 'restored': 1})
            self.assertEqual(path.read_bytes(), raw)
            self.assertEqual(F.sha(path), descriptor['sha256'])
        finally:
            if realfile and path.read_bytes() != raw:
                path.write_bytes(raw)
            evidence = {'kind': label, 'realfile': realfile, **state,
                        'A_sha256': hashlib.sha256(raw).hexdigest(), 'B_sha256': hashlib.sha256(changed).hexdigest(),
                        'final_sha256': F.sha(path), 'path': str(path)}
            with (path.parent / (label + '.race.json')).open('x') as stream:
                json.dump(evidence, stream, sort_keys=True, indent=2)

    def probe(self, case_id, realfile):
        frame, resource, process, identity, collector = self.fixture(case_id)
        descriptor = {'ready': resource, 'resource': resource, 'process': process, 'collector': collector}[case_id]
        replacement = F.receipt_json(descriptor)
        replacement.update({'finished_ns': 999999, 'finished_monotonic_ns': 999999} if case_id == 'process'
                           else {'deadline_ns': identity['deadline_ns'] + M.NS, 'watcher_pid': 999})
        with self.race(descriptor, replacement, realfile, case_id):
            if case_id == 'ready':
                self.assertEqual(A.ready_identity(frame), identity)
            elif case_id in ('resource', 'process'):
                adapter = types.SimpleNamespace()
                A.resume_resource(adapter, frame)
                self.assertEqual(adapter.identity, identity)
                self.assertEqual((adapter.last_wall, adapter.last_mono), (901, 902))
            else:
                mapping = {collector['path']: collector['sha256']}
                with patch.object(V, 'revalidate_and_source_map', return_value=mapping):
                    self.assertEqual(A.complete_git_sources(frame), mapping)

    def test_unit_receipt_aba_all_four(self):
        for case_id in ('ready', 'resource', 'process', 'collector'):
            with self.subTest(case_id=case_id):
                self.probe(case_id, False)

    def test_realfile_receipt_aba_all_four(self):
        for case_id in ('ready', 'resource', 'process', 'collector'):
            with self.subTest(case_id=case_id):
                self.probe(case_id, True)

    def test_strict_authenticated_raw_rejects_duplicate_and_nonfinite(self):
        raws = {'duplicate': b'{"deadline_ns":1,"deadline_ns":2}', 'nan': b'{"deadline_ns":NaN}',
                'positive-infinity': b'{"deadline_ns":Infinity}', 'negative-infinity': b'{"deadline_ns":-Infinity}'}
        for case_id in ('duplicate', 'nan', 'positive-infinity', 'negative-infinity'):
            with self.subTest(case_id=case_id):
                with self.assertRaises(ValueError):
                    F.receipt_json(F.write(self.path / (case_id + '.json'), raws[case_id]))

    def test_sealed_bootstrap_record_tamper_rejected(self):
        frame, resource, process, identity, collector = self.fixture('sealed')
        path = frame / 'bootstrap-checkpoints/0.json'
        value = F.load(path)
        value['observed']['deadline_ns'] += M.NS
        path.write_text(json.dumps(value))
        with self.assertRaisesRegex(ValueError, 'descriptor changed'):
            A.bootstrap_deadline(frame)

    def test_deadline_stdout_cannot_replace_bootstrap_authority(self):
        frame, resource, process, identity, collector = self.fixture('deadline')
        (frame.parent / 'deadline.stdout').write_bytes(b'99999999999\n')
        with self.assertRaisesRegex(ValueError, 'descriptor changed'):
            A.bootstrap_deadline(frame)

    def test_missing_sealed_bootstrap_entry_has_no_path_fallback(self):
        frame, resource, process, identity, collector = self.fixture('missing')
        seal = frame / 'msrv-source-seal.json'
        value = F.load(seal)
        del value['files'][str(frame / 'bootstrap-checkpoints/0.json')]
        seal.write_text(json.dumps(value))
        with self.assertRaises(KeyError):
            A.bootstrap_deadline(frame)

    def test_later_reverify_missing_seal_never_uses_unsealed_bootstrap(self):
        frame, resource, process, identity, collector = self.fixture('missing-seal')
        (frame / 'msrv-source-seal.json').rename(frame / 'removed-source-seal.json')
        with patch.object(V, 'revalidate_and_source_map', return_value={collector['path']: collector['sha256']}):
            with self.assertRaises(FileNotFoundError):
                A.complete_git_sources(frame)

    def test_seal_snapshot_removal_cannot_downgrade_record_authentication(self):
        frame, resource, process, identity, collector = self.fixture('seal-snapshot')
        seal = frame / 'msrv-source-seal.json'
        removed = frame / 'removed-source-seal.json'
        original_load = F.load
        snapshots = []
        def load(path):
            value = original_load(path)
            if Path(path) == seal:
                snapshots.append(value)
                seal.rename(removed)
            elif Path(path) == frame.parent / 'startup-ready-receipt.json' or Path(path).parent == frame / 'bootstrap-checkpoints':
                self.fail('sealed record downgraded to unauthenticated path load')
            return value
        mapping = {collector['path']: collector['sha256']}
        try:
            with patch.object(F, 'load', load), patch.object(V, 'revalidate_and_source_map', return_value=mapping):
                self.assertEqual(A.complete_git_sources(frame), mapping)
            self.assertEqual(len(snapshots), 1)
        finally:
            if removed.exists():
                removed.rename(seal)

    def test_collector_map_sha_is_mandatory(self):
        frame, resource, process, identity, collector = self.fixture('map')
        with patch.object(V, 'revalidate_and_source_map', return_value={collector['path']: '0' * 64}):
            with self.assertRaisesRegex(ValueError, 'descriptor changed'):
                A.complete_git_sources(frame)

    def test_collector_deadline_cannot_borrow_alternate_raw(self):
        frame, resource, process, identity, collector = self.fixture('wrong-deadline')
        replacement = {'deadline_ns': identity['deadline_ns'] + M.NS}
        path = Path(collector['path'])
        path.write_text(json.dumps(replacement))
        different = F.descriptor(path)
        with self.race(different, {'deadline_ns': identity['deadline_ns']}, True, 'alternate-deadline'):
            with patch.object(V, 'revalidate_and_source_map', return_value={different['path']: different['sha256']}):
                with self.assertRaisesRegex(ValueError, 'collector deadline differs'):
                    A.complete_git_sources(frame)

    def test_real_git_pure_map_reauthenticated_before_deadline_use(self):
        fixture = GitFixtures.GitV2('test_production_fixed_entry_and_independent_verifier')
        fixture.path = self.path
        fixture.fixture()
        deadline = time.monotonic_ns() + M.NS
        from scripts.testing.git_object_sdk import msrv_git_collect as C
        mapping = C.collect_and_source_map(fixture.frame, fixture.metadata, fixture.lock, deadline)
        F.dump(fixture.frame / 'metadata.json', fixture.metadata)
        source = fixture.package['source']
        F.write(fixture.frame / 'after.toml',
                ('[[package]]\nname="tiny"\nversion="1.0.0"\nsource="' + source + '"\n').encode())
        bootstrap(fixture.frame, deadline)
        descriptor = {'path': str(fixture.frame / 'git-collector-receipt.json'),
                      'sha256': mapping[str(fixture.frame / 'git-collector-receipt.json')]}
        old_verify = V.revalidate_and_source_map
        verified = []
        def verify(*args):
            result = old_verify(*args)
            verified.append(result)
            return result
        replacement = F.receipt_json(descriptor)
        replacement['deadline_ns'] += M.NS
        with patch.object(V, 'revalidate_and_source_map', verify):
            with self.race(descriptor, replacement, True, 'real-git-collector', when=lambda: bool(verified)):
                self.assertEqual(A.complete_git_sources(fixture.frame), mapping)
        self.assertEqual(len(verified), 1)

    def common_resource(self, case_id):
        frame, ready, process, identity, collector = self.fixture(case_id)
        tick, wall = time.monotonic_ns(), time.time_ns()
        target = frame.parent / 'target'
        target.mkdir()
        target_id = f'{target.stat().st_dev}:{target.stat().st_ino}'
        values = {'free_kib': 12582912, 'target_kib': 0, 'target_identity': target_id}
        initial = F.dump(frame.parent / 'initial.json', {'values': values})
        latest = F.dump(frame.parent / 'latest.json', {'values': values})
        foreign_raw = F.write(frame.parent / 'foreign.stdout', b'')
        foreign = F.dump(frame.parent / 'foreign.json', {'started_monotonic_ns': tick - 10,
            'finished_monotonic_ns': tick - 5, 'classification': 'no-foreign-rust', 'raw': foreign_raw})
        value = {**F.receipt_json(ready), 'frame_id': 'f', 'run_id': 'r', 'controller_sha256': 'c' * 64,
                 'sample_ns': tick - 10, 'finished_ns': tick - 5,
                 'initial_sample': initial, 'latest_sample': latest, 'foreign_observation': foreign}
        receipt = F.dump(frame.parent / 'current-resource.json', value)
        index = frame.parent / 'resource-receipts/index.json'
        index.write_text(json.dumps(receipt))
        ps = F.dump(frame.parent / 'current-process.json', {'started_monotonic_ns': tick + 2000,
            'finished_monotonic_ns': tick + 3000, 'started_ns': wall + 2000, 'finished_ns': wall + 3000})
        binding = {'frame_id': 'f', 'run_id': 'r', 'controller_sha256': 'c' * 64}
        adapter = M.FixedAdapter(frame, binding)
        adapter.identity = identity
        descriptors = {'resource': receipt, 'initial': initial, 'latest': latest, 'foreign': foreign, 'process': ps}
        descriptor = descriptors[case_id]
        replacement = deepcopy(F.receipt_json(descriptor))
        if case_id == 'resource':
            replacement['watcher_pid'] = 999
        elif case_id in ('initial', 'latest'):
            replacement['values']['free_kib'] = 0
        elif case_id == 'foreign':
            replacement['classification'] = 'foreign-rust'
        else:
            replacement['finished_monotonic_ns'] = 0
        with patch.object(adapter, 'policy', return_value={'owned_root': str(target)}), \
             patch.object(M, 'capture_ps', return_value=(ps, {})), patch.object(M, 'live_topology'), \
             patch.object(M.time, 'monotonic_ns', side_effect=[tick, tick + 1000, tick + 4000]), \
             patch.object(M.time, 'time_ns', side_effect=[wall, wall + 4000]):
            with self.race(descriptor, replacement, True, 'common-' + case_id):
                observed = adapter.resource_checkpoint('finite', frame, binding)
                self.assertEqual(observed['resource_receipt'], receipt)
                self.assertEqual(adapter.identity, identity)
                self.assertEqual((adapter.last_mono, adapter.last_wall), (tick + 4000, wall + 4000))

    def test_common_resource_authenticated_sample_and_process_raw(self):
        for case_id in ('resource', 'initial', 'latest', 'foreign', 'process'):
            with self.subTest(case_id=case_id):
                self.common_resource(case_id)
