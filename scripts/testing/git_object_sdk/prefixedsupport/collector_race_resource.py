"""リソースとプロセスの同一性を照合する入力。"""

from copy import deepcopy
import json
import time
from unittest.mock import patch

from .. import msrv_files as F, msrv_adapter as M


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
