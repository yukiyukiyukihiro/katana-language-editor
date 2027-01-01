"""HOST unit data only. No E2E, ownership, Cargo, registry, or provenance claim."""

import json
import unittest
from unittest.mock import patch

from .prefixedsupport.resolver_case_inputs import prepare, scratch, create_file


G = M = F = A = IO = POST = SOURCE = BASE = None


class ResolverCase(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        global G, M, F, A, IO, POST, SOURCE, BASE
        G, M, F, A, IO, POST, SOURCE, BASE = prepare(cls, __file__)

    def setUp(self):
        self.fixture.configure_case(self)


class Files(ResolverCase):
    def setUp(self):
        super().setUp()
        self.path = scratch(self, BASE)

    file = create_file


class ShellTests(Files):
    def setUp(self):
        super().setUp()
        self.p = patch.object(G, 'OUT', self.path)
        self.p.start()
        self.addCleanup(self.p.stop)
        for name in ('shell-postflight-finalized.txt', 'postflight-exit.txt', 'exit.txt', 'stage-exit.txt'):
            self.file(name, b'0\n')
        for name in ('remaining-stage-group.txt', 'remaining-rust-processes.txt'):
            self.file(name, b'')
        self.summary = dict.fromkeys(('gate_exit', 'snapshot_exit', 'snapshot_compare_exit', 'frame_compare_exit',
            'output_compare_exit', 'lock_after_hash_exit', 'final_sample_exit', 'rust_scan_exit',
            'group_scan_exit', 'acceptance_compare_exit', 'summary_exit'), '0')
        self.summary.update(scope_note='Only narrow cargo/rustc/rustdoc process-name and recorded stage-group observations; no global descendant absence claim',
            unrelated_rust_policy='Observed separately; only owned stage-group absence is a postflight requirement')
        self.save()

    def save(self):
        (self.path / 'postflight-summary.txt').write_text(''.join(k + '=' + v + '\n' for k, v in self.summary.items()))

    def assert_failed_receipt(self):
        with (patch.object(G, 'Scope', side_effect=AssertionError('must reject shell before scope')),
              patch.object(G, 'partial', return_value={'unit_data': True}), self.assertRaises(ValueError)):
            G.postflight()
        self.assertEqual(G.load(self.path / 'resolver-postflight.json')['state'], 'failed')

    def test_F4_finalized_full_summary_required(self):
        self.assertEqual(len(G.shell_postflight()), 7)

    def test_F4_ps_failure(self):
        self.summary['rust_scan_exit'] = '1'
        self.save()
        with self.assertRaises(ValueError):
            G.shell_postflight()
        self.assert_failed_receipt()

    def test_F4_group_scan_failure(self):
        self.summary['group_scan_exit'] = '1'
        self.save()
        with self.assertRaises(ValueError):
            G.shell_postflight()
        self.assert_failed_receipt()

    def test_F4_summary_save_failure(self):
        self.summary['summary_exit'] = '1'
        self.save()
        with self.assertRaises(ValueError):
            G.shell_postflight()
        self.assert_failed_receipt()

    def test_F4_summary_missing(self):
        (self.path / 'postflight-summary.txt').rename(self.path / 'saved-summary.txt')
        with self.assertRaises(FileNotFoundError):
            G.shell_postflight()
        self.assert_failed_receipt()

    def test_F4_postflight_result_missing(self):
        (self.path / 'postflight-exit.txt').rename(self.path / 'saved-exit.txt')
        with self.assertRaises(FileNotFoundError):
            G.shell_postflight()
        self.assert_failed_receipt()

    def test_F4_postflight_failed(self):
        (self.path / 'postflight-exit.txt').write_bytes(b'1\n')
        with self.assertRaises(ValueError):
            G.shell_postflight()

    def test_F4_cleanup_failed_never_resolved(self):
        self.file('shell-cleanup-failed.txt', b'4\n')
        with patch.object(G, 'partial', return_value={'unit_data': True}), self.assertRaises(ValueError):
            G.postflight()
        self.assertEqual(G.load(self.path / 'resolver-postflight.json')['state'], 'failed')

    def test_F4_summary_component_missing(self):
        del self.summary['final_sample_exit']
        self.save()
        with self.assertRaises(ValueError):
            G.shell_postflight()

    def test_F4_group_residual(self):
        (self.path / 'remaining-stage-group.txt').write_bytes(b'unit residual\n')
        with self.assertRaises(ValueError):
            G.shell_postflight()

    def test_F4_summary_duplicate_rejected(self):
        with (self.path / 'postflight-summary.txt').open('a') as stream:
            stream.write('gate_exit=0\n')
        with self.assertRaises(ValueError):
            G.shell_postflight()

    def test_F4_success_dispatch_only_final_cleanup_success_branch(self):
        source = (POST / 'controller/resolver_run.sh').read_text()
        cleanup = source[source.index('cleanup_exit() {'):source.index("trap 'cleanup_exit")]
        self.assertIn('  else\n    # 成功receipt', cleanup)
        self.assertEqual(cleanup.count('"$guard" postflight || exiting=4'), 2)
        self.assertNotIn('"$guard" postflight || exit 4', source)
        self.assertLess(cleanup.index('[[ $interrupted -eq 0 ]] || exiting=130'),
                        cleanup.index('shell-cleanup-failed.txt'))
