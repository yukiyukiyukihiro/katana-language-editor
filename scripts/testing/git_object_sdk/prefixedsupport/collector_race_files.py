"""監視開始時の証跡と実ファイルを差し替える単体試験の入力。"""
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import time
from unittest.mock import patch

from .. import msrv_files as F, msrv_adapter as M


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
