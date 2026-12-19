"""Real filesystem regressions for the private prepared launch boundary."""

import subprocess
import sys
import time
import unittest

from runner_platform import InventoryError
from runner_platform.collection_test_support import CollectionFixture
from runner_platform.collection_contract import SENTINEL, cache_prefix, load_context_snapshot
from runner_platform.collection_readiness_observation import ProcessObservation
from runner_platform.common import read_json
from runner_platform.native import launch_child


class PreparedChildTests(CollectionFixture, unittest.TestCase):
    def collect_observed(self, action):
        previous = sys.getprofile()
        observation = ProcessObservation(self, None)
        results = []
        observation.execute(lambda: results.append(action()))
        observation.capture()
        self.assertIs(sys.getprofile(), previous)
        self.assertIsNone(observation.primary)
        self.assertEqual(observation.errors, [])
        self.assertEqual(len(results), 1)
        self.assertEqual(len(observation.records), 1)
        self.assertTrue(observation.records[0]['complete'])
        self.assertEqual(observation.deadline, self.last_launch['deadline'])
        return results[0], dict(self.last_launch), observation.records[0]

    def assert_invocation(self, path, launch):
        invocation = read_json(path.parent / 'invocation.json')
        self.assertEqual(invocation['deadline'], launch['deadline'])
        self.assertEqual(launch['deadline'] - launch['started'], launch['seconds'])
        self.assertEqual(invocation['argv'], [sys.executable, '-I', '-S', '-B', '-X',
            'pycache_prefix=' + str(cache_prefix(path)),
            str(self.testing / 'runner_platform/collection_bootstrap.py'), SENTINEL + str(path)])

    def assert_recovered(self, record):
        self.assertIs(type(record['returncode']), int)
        self.assertEqual(record['returncode'], 0)
        self.assertEqual(record['repeated_wait'], 0)
        self.assertEqual(record['wait_errors'], [])
        self.assertTrue(all(record['pipes_closed'].values()))
        self.assertEqual(record['workers_alive'], dict(stdout=False, stderr=False, stdin=False, wait=False))

    def prepared(self):
        inventory, _ = self.reviewed()
        path, context = self.context(inventory)
        return path, context, self.prepare_launch(path)

    def assert_no_spawn(self, action, error):
        previous = sys.getprofile()
        processes = []
        def observe(frame, event, value):
            if event == "call" and frame.f_code is subprocess.Popen.__init__.__code__:
                processes.append(frame)
        sys.setprofile(observe)
        try:
            with self.assertRaises(error):
                action()
        finally:
            sys.setprofile(previous)
        self.assertEqual(processes, [])

    def test_prepared_rejects_changed_source(self):
        path, _, prepared = self.prepared()
        self.write("test_sample.py", "import unittest\n")
        self.assert_no_spawn(lambda: self.launch_prepared(prepared, 0.5), InventoryError)

    def test_prepared_rejects_added_and_deleted_source(self):
        path, _, prepared = self.prepared()
        extra = self.write("extra.py", "")
        self.assert_no_spawn(lambda: self.launch_prepared(prepared, 0.5), InventoryError)
        extra.unlink()
        (self.testing / "test_sample.py").unlink()
        self.assert_no_spawn(lambda: self.launch_prepared(prepared, 0.5), InventoryError)

    def test_prepared_rejects_context_semantic_change(self):
        path, _, prepared = self.prepared()
        raw = path.read_bytes().replace(b'"mode":"discover"', b'"mode":"main_only"')
        path.write_bytes(raw)
        self.assert_no_spawn(lambda: self.launch_prepared(prepared, 0.5), InventoryError)

    def test_prepared_rejects_context_raw_bytes_change(self):
        path, context, prepared = self.prepared()
        changed = path.read_bytes() + b" \n"
        path.write_bytes(changed)
        self.assertEqual(load_context_snapshot(path), (changed, context))
        self.assert_no_spawn(lambda: self.launch_prepared(prepared, 0.5), InventoryError)

    def test_prepared_rejects_source_symlink(self):
        path, _, prepared = self.prepared()
        link = self.testing / "linked.py"
        link.symlink_to(self.testing / "test_sample.py")
        self.expected_archive_rejection = f"symlink in source scope: {link}"
        self.assert_no_spawn(lambda: self.launch_prepared(prepared, 0.5), InventoryError)

    def test_prepared_rejects_existing_output(self):
        path, _, prepared = self.prepared()
        (path.parent / "observation.json").write_bytes(b"{}")
        self.assert_no_spawn(lambda: self.launch_prepared(prepared, 0.5), InventoryError)

    def test_normal_expired_deadline_does_not_spawn(self):
        inventory, _ = self.reviewed()
        path, _ = self.context(inventory)
        self.assert_no_spawn(lambda: launch_child(path, time.monotonic() - 1), TimeoutError)

    def test_prepared_and_normal_collect_equivalent_candidates(self):
        inventory, _ = self.reviewed()
        normal_path, _ = self.context(inventory)
        prepared_path, _ = self.context(inventory)
        prepared = self.prepare_launch(prepared_path)
        (normal, normal_child), normal_launch, normal_owner = self.collect_observed(lambda: self.launch(normal_path))
        (actual, child), prepared_launch, prepared_owner = self.collect_observed(lambda: self.launch_prepared(prepared))
        self.assertEqual(actual["candidates"], normal["candidates"])
        self.assertEqual((child["mode"], child["script"], child["exit"]),
                         (normal_child["mode"], normal_child["script"], normal_child["exit"]))
        self.assertEqual({key: value for key, value in actual.items() if key != 'nonce'},
                         {key: value for key, value in normal.items() if key != 'nonce'})
        for path, launch, owner, result in ((normal_path, normal_launch, normal_owner, normal),
                                           (prepared_path, prepared_launch, prepared_owner, actual)):
            self.assert_invocation(path, launch)
            self.assert_recovered(owner)
            self.assertEqual(result['nonce'], read_json(path)['nonce'])
            self.assertEqual(read_json(path.parent / 'observation.json'), result)
            self.assertEqual(read_json(path.parent / 'exit.json'), dict(exit=0))
            self.assertEqual((path.parent / 'source-before.json').read_bytes(),
                             (path.parent / 'source-after.json').read_bytes())
            self.assertEqual((path.parent / 'stdout.log').read_bytes(), b'')
            self.assertEqual((path.parent / 'stderr.log').read_bytes(), b'')
        for name in ('source-before.json', 'source-after.json', 'stdout.log', 'stderr.log', 'exit.json'):
            self.assertEqual((normal_path.parent / name).read_bytes(), (prepared_path.parent / name).read_bytes())
