"""受付の順序・封印・段階ごとの失敗を実行前後で観測する。"""

import time
from unittest.mock import patch

from .. import acceptance as A, msrv_adapter as M, msrv_files as F, msrv_git_collect as C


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


def seal_before_audit(self):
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
