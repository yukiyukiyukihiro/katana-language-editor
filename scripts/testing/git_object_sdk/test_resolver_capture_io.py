"""F1-F4 synthetic filesystem and stubbed process unit regressions only."""
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from .prefixedsupport import resolver_io_cases as cases
from .prefixedsupport import resolver_normal_fixtures as fixtures

G = IO = POST = BASE = None


class Files(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        global G, IO, POST, BASE
        cls.fixture = fixtures.ResolverFixture(__file__)
        cls.addClassCleanup(cls.fixture.close)
        G, IO = cls.fixture.guard, cls.fixture.io
        POST, BASE = cls.fixture.post, cls.fixture.run

    def setUp(self):
        scratch = BASE / 'tests/scratch'
        scratch.mkdir(parents=True, exist_ok=True)
        self.path = Path(tempfile.mkdtemp(prefix=self._testMethodName + '-', dir=scratch))

    def file(self, name, raw=b'unit fixture'):
        path = self.path / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(raw)
        return path


class CaptureTests(Files):
    def setUp(self):
        super().setUp()
        cases.prepare_capture(self, G, IO)

    def checkpoint(self, phase):
        self.events.append(phase)

    def test_F2_spawned_checkpoint_exception_no_cargo_kill(self):
        def checkpoint(phase):
            self.checkpoint(phase)
            if phase == 'spawned':
                raise ValueError('unit resource failure')
        with self.assertRaises(ValueError):
            IO._capture_resolver_process(self.role, checkpoint)
        self.assertLess(self.events.index('owned-original-timeout-stop'), self.events.index('wait'))
        record = IO.loads((self.destination / 'process.json').read_bytes())
        self.assertFalse(record['completed'])
        self.assertIn('watcher-must-reap-owned-group', record['reap_scope'])

    def test_F2_wait_signal_exception_owned_stop_grace_reap(self):
        self.waits = iter([KeyboardInterrupt(), -15])
        with self.assertRaises(KeyboardInterrupt):
            IO._capture_resolver_process(self.role, self.checkpoint)
        self.assertEqual(self.events[-3:], ['wait', 'owned-original-timeout-stop', 'wait'])

    def test_F2_escaped_group_no_cargo_kill(self):
        with patch.object(IO.os, 'getpgid', return_value=os.getpgrp() + 1), self.assertRaises(ValueError):
            IO._capture_resolver_process(self.role, self.checkpoint)
        self.assertIn('owned-original-timeout-stop', self.events)

    def test_F2_stop_failure_still_reaps_no_direct_signal(self):
        self.guard.request_capture_stop = lambda: (_ for _ in ()).throw(ValueError('unit unavailable'))
        with self.assertRaises(ValueError), patch.object(IO.os, 'getpgid', side_effect=ValueError('unit topology')):
            IO._capture_resolver_process(self.role, self.checkpoint)
        self.assertIn('wait', self.events)
        self.assertEqual(IO.loads((self.destination / 'process.json').read_bytes())['stop_error'], 'ValueError')

    def test_F2_before_spawn_exception_starts_nothing(self):
        with self.assertRaises(ValueError):
            IO._capture_resolver_process(self.role, lambda phase: (_ for _ in ()).throw(ValueError('unit preflight')))
        IO.subprocess.Popen.assert_not_called()

    def test_F2_after_reap_exception_requests_owned_stop(self):
        def checkpoint(phase):
            if phase == 'after-reap':
                raise ValueError('unit source changed after wait')
        with self.assertRaises(ValueError):
            IO._capture_resolver_process(self.role, checkpoint)
        self.assertIn('owned-original-timeout-stop', self.events)
        self.assertTrue((self.destination / 'capture-exception.json').is_file())

    def test_F2_raw_descriptor_exception_requests_owned_stop(self):
        with patch.object(IO, 'descriptor', side_effect=ValueError('unit cap')), self.assertRaises(ValueError):
            IO._capture_resolver_process(self.role, self.checkpoint)
        self.assertIn('owned-original-timeout-stop', self.events)

    def test_F2_reap_interrupted_records_pending_not_success(self):
        self.waits = iter([KeyboardInterrupt(), KeyboardInterrupt()])
        with self.assertRaises(KeyboardInterrupt):
            IO._capture_resolver_process(self.role, self.checkpoint)
        value = IO.loads((self.destination / 'process.json').read_bytes())
        self.assertIsNone(value['exit_code'])
        self.assertFalse(value['completed'])
        self.assertEqual(value['reap_error'], 'KeyboardInterrupt')

    def test_F2_fixed_watcher_consumes_request_before_completion(self):
        cases.assert_watcher_contract(self, POST)

    def test_F3_wait_boundary_before_save_and_checkpoint(self):
        IO._capture_resolver_process(self.role, self.checkpoint)
        self.assertLess(self.events.index(('boundary', 0)), self.events.index('after-reap'))

    def test_F2_legacy_default_capture_ast_unchanged(self):
        cases.assert_capture_ast(self, POST)


class BoundaryTests(Files):
    def setUp(self):
        super().setUp()
        cases.prepare_boundary(self, G)

    def test_F3_closed_before_after_reap_and_candidate(self):
        G.update_wait_boundary(0)
        self.assertTrue((self.frame / 'lock-window-closed.json').exists())
        self.assertFalse((self.frame / 'updated-lock.json').exists())
        self.scope.verify_lock_for_current_role()
        G.capture_candidate(self.scope, {})

    def test_F3_after_wait_checkpoint_reports_immutable_window(self):
        (self.frame / 'guard-checkpoints').mkdir()
        G.update_wait_boundary(0)
        result = self.scope.retain_checkpoint('after-reap', {'unit_data': True})
        self.assertEqual(G.decode(G.receipt(result))['lock_window'], 'immutable')

    def test_F3_same_bytes_new_inode_after_exit_rejected(self):
        G.update_wait_boundary(0)
        self.file('replacement', self.path_lock.read_bytes()).replace(self.path_lock)
        with self.assertRaises(ValueError):
            self.scope.verify_lock_for_current_role()

    def test_F3_different_bytes_after_exit_never_candidate(self):
        G.update_wait_boundary(0)
        self.path_lock.write_bytes(b'partial')
        with self.assertRaises(ValueError):
            G.capture_candidate(self.scope, {})
        self.assertFalse((self.frame / 'updated-lock.json').exists())

    def test_F3_absence_exit0_never_retry_candidate(self):
        self.path_lock.rename(self.root / 'absent.lock')
        with self.assertRaises(FileNotFoundError):
            G.update_wait_boundary(0)
        self.path_lock.write_bytes(fixtures.lock(fixtures.packages(G, True)))
        with self.assertRaises(FileNotFoundError):
            G.capture_candidate(self.scope, {})

    def test_F3_partial_exit0_never_candidate(self):
        self.path_lock.write_bytes(b'partial')
        G.update_wait_boundary(0)
        with self.assertRaises(ValueError):
            G.capture_candidate(self.scope, {})
        self.assertFalse((self.frame / 'updated-lock.json').exists())

    def test_F3_nonzero_closes_window_no_candidate(self):
        with self.assertRaises(ValueError):
            G.update_wait_boundary(17)
        self.assertTrue((self.frame / 'lock-window-closed.json').exists())
        self.assertFalse((self.frame / 'candidate.lock').exists())

    def test_F3_swap_between_fd_read_and_path_identity(self):
        original = G.os.fstat
        count = 0
        inode = self.path_lock.stat().st_ino
        def fstat(fd):
            nonlocal count
            info = original(fd)
            if info.st_ino == inode:
                count += 1
            if info.st_ino == inode and count == 2:
                self.file('replacement', self.path_lock.read_bytes()).replace(self.path_lock)
            return info
        with patch.object(G.os, 'fstat', side_effect=fstat), self.assertRaises(ValueError):
            G.update_wait_boundary(0)
        self.assertFalse((self.frame / 'update-wait-boundary.json').exists())

    def test_F3_symlink_rejected(self):
        self.path_lock.rename(self.root / 'actual.lock')
        self.path_lock.symlink_to(self.root / 'actual.lock')
        with self.assertRaises(ValueError):
            G.update_wait_boundary(0)

    def test_F3_actual_capture_boundary_rejects_after_reap_swap(self):
        cases.reject_after_reap_swap(self, G, IO)

    def test_F3_before_wait_swap_allowed_but_retained_at_exit(self):
        self.file('replacement', self.path_lock.read_bytes()).replace(self.path_lock)
        self.scope.verify_lock_for_current_role()
        G.update_wait_boundary(0)
        value = G.capture_candidate(self.scope, {})
        self.assertEqual(value['actual_root_stat']['ino'], self.path_lock.stat().st_ino)
