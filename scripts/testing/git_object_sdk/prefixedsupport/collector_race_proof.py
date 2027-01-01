"""同一スナップショットでの再開、期限、実 Git 検証の観測。"""

import json
from pathlib import Path
import time
import types
from unittest.mock import patch

from .. import acceptance as A, acceptance_entry as entry, msrv_files as F, msrv_adapter as M
from .. import msrv_git_verify as V
from .collector_race_files import bootstrap


def resume_snapshot_retirement_uses_one_map_for_both_records(self):
    frame, resource, process, identity, collector = self.fixture('resume-snapshot')
    seal, retired = frame / 'msrv-source-seal.json', frame / 'retired-seal.json'
    original_load, original_record = F.load, entry.bootstrap_record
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
        with patch.object(F, 'load', load), patch.object(entry, 'bootstrap_record', record):
            A.resume_resource(adapter, frame)
        self.assertEqual(len(snapshots), 1)
        self.assertEqual(len(maps), 2)
        self.assertIs(maps[0], maps[1])
        self.assertEqual(adapter.identity, identity)
        self.assertEqual((adapter.last_wall, adapter.last_mono), (901, 902))
    finally:
        if retired.exists():
            retired.rename(seal)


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


def seal_snapshot_removal_cannot_downgrade_record_authentication(self):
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


def real_git_pure_map_reauthenticated_before_deadline_use(self, GitFixtures):
    fixture = GitFixtures.GitV2('test_production_fixed_entry_and_independent_verifier')
    fixture.path = self.path
    fixture.fixture()
    deadline = time.monotonic_ns() + M.NS
    mapping = fixture.collect(deadline)
    F.dump(fixture.frame / 'metadata.json', fixture.metadata)
    source = fixture.package['source']
    F.write(fixture.frame / 'after.toml',
            ('[[package]]\nname="tiny"\nversion="1.0.0"\nsource="' + source + '"\n').encode())
    bootstrap(fixture.frame, deadline)
    descriptor = {'path': str(fixture.frame / 'git-collector-receipt.json'),
                  'sha256': mapping[str(fixture.frame / 'git-collector-receipt.json')]}
    old_verify = fixture.complete_verifier()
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


def sealed_bootstrap_record_tamper_rejected(self):
    frame, resource, process, identity, collector = self.fixture('sealed')
    path = frame / 'bootstrap-checkpoints/0.json'
    value = F.load(path)
    value['observed']['deadline_ns'] += M.NS
    path.write_text(json.dumps(value))
    with self.assertRaisesRegex(ValueError, 'descriptor changed'):
        A.bootstrap_deadline(frame)


def deadline_stdout_cannot_replace_bootstrap_authority(self):
    frame, resource, process, identity, collector = self.fixture('deadline')
    (frame.parent / 'deadline.stdout').write_bytes(b'99999999999\n')
    with self.assertRaisesRegex(ValueError, 'descriptor changed'):
        A.bootstrap_deadline(frame)


def missing_sealed_bootstrap_entry_has_no_path_fallback(self):
    frame, resource, process, identity, collector = self.fixture('missing')
    seal = frame / 'msrv-source-seal.json'
    value = F.load(seal)
    del value['files'][str(frame / 'bootstrap-checkpoints/0.json')]
    seal.write_text(json.dumps(value))
    with self.assertRaises(KeyError):
        A.bootstrap_deadline(frame)


def later_reverify_missing_seal_never_uses_unsealed_bootstrap(self):
    frame, resource, process, identity, collector = self.fixture('missing-seal')
    (frame / 'msrv-source-seal.json').rename(frame / 'removed-source-seal.json')
    with patch.object(V, 'revalidate_and_source_map', return_value={collector['path']: collector['sha256']}):
        with self.assertRaises(FileNotFoundError):
            A.complete_git_sources(frame)


def collector_deadline_cannot_borrow_alternate_raw(self):
    frame, resource, process, identity, collector = self.fixture('wrong-deadline')
    replacement = {'deadline_ns': identity['deadline_ns'] + M.NS}
    path = Path(collector['path'])
    path.write_text(json.dumps(replacement))
    different = F.descriptor(path)
    with self.race(different, {'deadline_ns': identity['deadline_ns']}, True, 'alternate-deadline'):
        with patch.object(V, 'revalidate_and_source_map', return_value={different['path']: different['sha256']}):
            with self.assertRaisesRegex(ValueError, 'collector deadline differs'):
                A.complete_git_sources(frame)
