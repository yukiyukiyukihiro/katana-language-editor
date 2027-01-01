"""C1 deterministic unit races and real-file races, not live watcher E2E."""
from copy import deepcopy
import hashlib
import json
import os
from pathlib import Path
import tempfile
import types
import unittest
from unittest.mock import patch

from . import acceptance as A, msrv_files as F, msrv_adapter as M
from . import msrv_git_verify as V
from . import test_git_v2 as GitFixtures

from .prefixedsupport import collector_race_files as files, collector_race_proof as proof
from .prefixedsupport.collector_race_files import bootstrap
from .prefixedsupport.collector_race_resource import common_resource
from .prefixedsupport.normal_entry_fixtures import module_fixture


def setUpModule():
    global RUN
    RUN = module_fixture(__file__).run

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
        proof.resume_snapshot_retirement_uses_one_map_for_both_records(self)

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
        return files.fixture(self, name)

    def race(self, descriptor, replacement, realfile, label, when=None):
        return files.race(self, descriptor, replacement, realfile, label, when)

    def probe(self, case_id, realfile):
        proof.probe(self, case_id, realfile)

    def common_resource(self, case_id):
        common_resource(self, case_id)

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
        proof.sealed_bootstrap_record_tamper_rejected(self)

    def test_deadline_stdout_cannot_replace_bootstrap_authority(self):
        proof.deadline_stdout_cannot_replace_bootstrap_authority(self)

    def test_missing_sealed_bootstrap_entry_has_no_path_fallback(self):
        proof.missing_sealed_bootstrap_entry_has_no_path_fallback(self)

    def test_later_reverify_missing_seal_never_uses_unsealed_bootstrap(self):
        proof.later_reverify_missing_seal_never_uses_unsealed_bootstrap(self)

    def test_seal_snapshot_removal_cannot_downgrade_record_authentication(self):
        proof.seal_snapshot_removal_cannot_downgrade_record_authentication(self)

    def test_collector_map_sha_is_mandatory(self):
        frame, resource, process, identity, collector = self.fixture('map')
        with patch.object(V, 'revalidate_and_source_map', return_value={collector['path']: '0' * 64}):
            with self.assertRaisesRegex(ValueError, 'descriptor changed'):
                A.complete_git_sources(frame)

    def test_collector_deadline_cannot_borrow_alternate_raw(self):
        proof.collector_deadline_cannot_borrow_alternate_raw(self)

    def test_real_git_pure_map_reauthenticated_before_deadline_use(self):
        proof.real_git_pure_map_reauthenticated_before_deadline_use(self, GitFixtures)

    def test_common_resource_authenticated_sample_and_process_raw(self):
        for case_id in ('resource', 'initial', 'latest', 'foreign', 'process'):
            with self.subTest(case_id=case_id):
                self.common_resource(case_id)
