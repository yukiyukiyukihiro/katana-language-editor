"""N1/N2 regression units. Synthetic plans/processes are not OS or native receipts."""

import ast
from pathlib import Path
import subprocess
import tempfile
import types
import unittest
from unittest.mock import patch

from runner_platform import normal_unit as normal
from runner_platform.common import InventoryError, digest, packed, read_json

ROOT = Path(__file__).resolve().parents[2]


def fixture():
    rows, policy, observed, cases = [], {}, [], []
    files = sorted(normal.FILES)
    for number in range(167):
        path = files[number % 3] if number < 166 else 'scripts/testing/test_old.py'
        name = f'Example.test_case_{number}'
        source = path + '::' + name
        systems = ['linux', 'macos', 'windows'] if number < 97 else (
            ['linux', 'macos'] if number < 162 else ['macos'])
        row = dict(source_id=source, definition_hash='0' * 64, collection_mode='discover',
                   runtime_aliases=[], subtest_obligations=[])
        runtime = '.'.join(Path(path).with_suffix('').parts[2:]) + '.' + name
        rows.append(row)
        observed.append(dict(definition_file=path, definition_qualname=name, definition_hash='0' * 64,
                             method=name.split('.')[1], runtime_id=runtime, skipped=False, expected_failure=False))
        case = unittest.FunctionTestCase(lambda: None)
        case.id = lambda value=runtime: value
        cases.append(case)
        policy[source] = dict(classification='P' if number < 97 else ('G' if number < 162 else 'M'),
                              required_os=systems, positive_os=systems[:], negative_os=[], subtest_obligations=[])
    manifest = [dict(path=path, sha256='0' * 64) for path in sorted({row['source_id'].split('::')[0] for row in rows})]
    inventory = dict(schema_version=1, rows=rows, source_manifest=manifest, source_digest=digest(packed(manifest)))
    return inventory, dict(schema_version=1, sources=policy), observed, cases


class NormalDispatchTests(unittest.TestCase):
    def setUp(self):
        self.inventory, self.policy, self.observed, self.cases = fixture()

    def plan(self, system='macos'):
        with patch.object(normal, 'candidates', return_value=self.observed):
            return normal.dispatch(self.inventory, self.policy, self.cases, ROOT, system)

    def test_all_three_os_keep_every_old_discovered_case(self):
        for system in ('linux', 'macos', 'windows'):
            with self.subTest(system=system):
                plan = self.plan(system)
                self.assertEqual(plan['old_discovered'], [self.inventory['rows'][-1]['source_id']])
                self.assertEqual(list(plan['old_suite']), self.cases[-1:])

    def test_windows_runs_all_portable_and_no_foreign_setup(self):
        plan = self.plan('windows')
        self.assertEqual(len(plan['selected']), 97)
        self.assertEqual(len(plan['not_required']), 69)
        self.assertEqual(list(plan['new_suite']), self.cases[:97])

    def test_linux_and_macos_execute_all_declared_pairs(self):
        self.assertEqual(len(self.plan('linux')['selected']), 162)
        self.assertEqual(len(self.plan('macos')['selected']), 166)
        self.assertEqual(len(self.plan()['required_pairs']), 425)

    def test_unknown_os_is_fatal(self):
        with self.assertRaises(InventoryError):
            self.plan('freebsd')

    def test_missing_discovered_id_is_fatal(self):
        self.observed.pop()
        with self.assertRaises(InventoryError):
            self.plan()

    def test_duplicate_discovered_id_is_fatal(self):
        self.observed.append(self.observed[0])
        with self.assertRaises(InventoryError):
            self.plan()

    def test_unknown_discovered_id_is_fatal(self):
        self.observed[0]['definition_qualname'] = 'Unknown.test_one'
        with self.assertRaises(InventoryError):
            self.plan()

    def test_policy_union_missing_is_fatal(self):
        self.policy['sources'].pop(next(iter(self.policy['sources'])))
        with self.assertRaises(InventoryError):
            self.plan()

    def test_unknown_required_os_and_duplicate_pair_are_fatal(self):
        source = next(iter(self.policy['sources']))
        for label, systems in (('unknown', ['freebsd']), ('duplicate', ['linux', 'linux'])):
            with self.subTest(case=label):
                self.policy['sources'][source]['required_os'] = systems
                with self.assertRaises(InventoryError):
                    self.plan()

    def test_skip_or_expected_failure_declaration_is_fatal(self):
        for field in ('skipped', 'expected_failure'):
            with self.subTest(field=field):
                self.observed[0][field] = True
                with self.assertRaises(InventoryError):
                    self.plan()
                self.observed[0][field] = False

    def test_missing_completed_pair_is_fatal(self):
        plan = self.plan()
        with self.assertRaises(InventoryError):
            normal.verify_completed(plan, [[source, 'macos'] for source in plan['selected'][1:]])

    def test_duplicate_completed_pair_is_fatal(self):
        plan = self.plan()
        pairs = [[source, 'macos'] for source in plan['selected']]
        with self.assertRaises(InventoryError):
            normal.verify_completed(plan, pairs + pairs[:1])

    def test_foreign_completed_pair_is_not_a_pass(self):
        plan = self.plan('windows')
        pairs = [[source, 'windows'] for source in plan['selected']]
        pairs[0][1] = 'linux'
        with self.assertRaises(InventoryError):
            normal.verify_completed(plan, pairs)

    def test_exact_completed_pair_domain_passes(self):
        plan = self.plan()
        normal.verify_completed(plan, [[source, 'macos'] for source in plan['selected']])

    def test_real_limit_case_has_no_fixed_value_override(self):
        sdk = ROOT / 'scripts/testing/git_object_sdk'
        fixture_source = (sdk / 'prefixedsupport/resolver_normal_fixtures.py').read_text()
        self.assertNotIn('resource_contract', fixture_source)
        self.assertNotIn('host_contract_patches', fixture_source)
        self.assertNotIn("'getpriority'", fixture_source)
        body = (sdk / 'test_resolver_guard.py').read_text()
        self.assertIn('resource.getrlimit(resource.RLIMIT_CPU), (180, 180)', body)
        self.assertIn('os.getpriority(os.PRIO_PROCESS, 0)', body)

    def test_only_original_limit_classification_changes_in_old148(self):
        policy = read_json(ROOT / normal.POLICY)['sources']
        source = normal.SDK + 'test_resolver_guard.py::AdditionalBoundaryTests.test_host_limits_are_real_not_self_reported'
        self.assertEqual(policy[source]['classification'], 'G')
        self.assertEqual(policy[source]['required_os'], ['linux', 'macos'])
        resolver = [value for key, value in policy.items() if normal.is_resolver(key)]
        self.assertEqual({kind: sum(value['classification'] == kind for value in resolver)
                          for kind in ('P', 'G', 'M')}, dict(P=97, G=65, M=4))

    def test_windows_launch_never_reads_posix_capture(self):
        plan = self.plan('windows')
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary)
            record = dict(host_os='windows')
            (output / 'resolver-result.json').write_bytes(packed(record))
            process = types.SimpleNamespace(wait=lambda **kwargs: 0)
            with (patch.object(normal.subprocess, 'Popen', return_value=process) as launch,
                  patch.object(normal.subprocess, 'run', side_effect=AssertionError('POSIX branch'))):
                self.assertEqual(normal.launch_resolver(ROOT, output, 'windows'), record)
            self.assertNotIn('capture.py', launch.call_args.args[0])

    def test_windows_timeout_kills_and_reaps_only_own_child(self):
        with tempfile.TemporaryDirectory() as temporary:
            process = unittest.mock.Mock()
            process.wait.side_effect = [subprocess.TimeoutExpired('unit', 180), 0]
            with patch.object(normal.subprocess, 'Popen', return_value=process):
                with self.assertRaisesRegex(InventoryError, '124'):
                    normal.launch_resolver(ROOT, Path(temporary), 'windows')
            process.kill.assert_called_once_with()
            self.assertEqual(process.wait.call_count, 2)
            self.assertEqual(process.wait.call_args_list, [unittest.mock.call(timeout=180), unittest.mock.call()])

    def test_posix_nonzero_propagates_and_capture_is_identical(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary)
            with patch.object(normal.subprocess, 'run', return_value=types.SimpleNamespace(returncode=7)):
                with self.assertRaisesRegex(InventoryError, '7'):
                    normal.launch_resolver(ROOT, output, 'macos')
            self.assertEqual(digest((output / 'capture.py').read_bytes()), normal.CAPTURE_SHA)

    def test_capture_cap_failure_does_not_launch(self):
        with tempfile.TemporaryDirectory() as temporary:
            with (patch.object(Path, 'read_bytes', return_value=b'changed cap'),
                  patch.object(normal.subprocess, 'run') as launch):
                with self.assertRaisesRegex(InventoryError, 'identity'):
                    normal.launch_resolver(ROOT, Path(temporary), 'linux')
            launch.assert_not_called()

    def test_posix_cap_api_failure_prevents_exec(self):
        tree = ast.parse((ROOT / normal.CAPTURE).read_bytes())
        function = next(node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name == 'main')
        resource = unittest.mock.Mock(RLIMIT_CPU=1, RLIMIT_FSIZE=2, RLIMIT_NOFILE=3)
        resource.setrlimit.side_effect = OSError('unit cap denied')
        os_api = unittest.mock.Mock(PRIO_PROCESS=0)
        os_api.getpriority.return_value = 19
        namespace = dict(sys=types.SimpleNamespace(dont_write_bytecode=True, argv=['capture', '--exec', 'unit.py']),
                         os=os_api, resource=resource)
        exec(compile(ast.Module(body=[function], type_ignores=[]), '<capture setup unit>', 'exec'), namespace)
        with self.assertRaisesRegex(OSError, 'cap denied'):
            namespace['main']()
        resource.setrlimit.assert_called_once_with(1, (180, 180))
        os_api.execv.assert_not_called()

    def test_posix_setup_keeps_every_original_cap_before_exec(self):
        tree = ast.parse((ROOT / normal.CAPTURE).read_bytes())
        function = next(node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name == 'main')
        resource = unittest.mock.Mock(RLIMIT_CPU=1, RLIMIT_FSIZE=2, RLIMIT_NOFILE=3)
        os_api = unittest.mock.Mock(PRIO_PROCESS=0)
        os_api.getpriority.return_value = 0
        os_api.execv.side_effect = RuntimeError('unit exec boundary')
        namespace = dict(sys=types.SimpleNamespace(dont_write_bytecode=True,
                         executable='python-unit', argv=['capture', '--exec', 'unit.py']), os=os_api, resource=resource)
        exec(compile(ast.Module(body=[function], type_ignores=[]), '<capture setup unit>', 'exec'), namespace)
        with self.assertRaisesRegex(RuntimeError, 'exec boundary'):
            namespace['main']()
        os_api.nice.assert_called_once_with(19)
        self.assertEqual(resource.setrlimit.call_args_list, [unittest.mock.call(1, (180, 180)),
            unittest.mock.call(2, (134217728, 134217728)), unittest.mock.call(3, (256, 256))])
        os_api.execv.assert_called_once_with('python-unit', ['python-unit', '-B', 'unit.py'])

    def test_posix_timeout_exit_is_not_success(self):
        with tempfile.TemporaryDirectory() as temporary:
            with patch.object(normal.subprocess, 'run', return_value=types.SimpleNamespace(returncode=124)):
                with self.assertRaisesRegex(InventoryError, '124'):
                    normal.launch_resolver(ROOT, Path(temporary), 'linux')

    def test_incomplete_or_skipped_execution_cannot_make_a_receipt(self):
        plan = self.plan()
        source = self.inventory['rows'][0]['source_id']
        plan['selected'] = [source]
        with tempfile.TemporaryDirectory() as temporary:
            with self.assertRaises(InventoryError):
                normal.run_selected(plan, unittest.TestSuite(), Path(temporary) / 'empty.json')
            def skipped():
                raise unittest.SkipTest('unit rejects skip')
            case = unittest.FunctionTestCase(skipped)
            case.id = self.cases[0].id
            with self.assertRaises(InventoryError):
                normal.run_selected(plan, unittest.TestSuite([case]), Path(temporary) / 'skip.json')

    def test_windows_kill_failure_still_reaps_and_fails(self):
        with tempfile.TemporaryDirectory() as temporary:
            process = unittest.mock.Mock()
            process.wait.side_effect = [subprocess.TimeoutExpired('unit', 180), 0]
            process.kill.side_effect = OSError('unit kill denied')
            with patch.object(normal.subprocess, 'Popen', return_value=process):
                with self.assertRaisesRegex(OSError, 'kill denied'):
                    normal.launch_resolver(ROOT, Path(temporary), 'windows')
            self.assertEqual(process.wait.call_count, 2)

    def test_normal_entry_is_connected_without_native_changes(self):
        justfile = (ROOT / 'Justfile').read_text()
        self.assertIn('python3 -m runner_platform.normal_unit', justfile)
        self.assertIn('d2_native_acceptance.py base-tests', justfile)


if __name__ == '__main__':
    unittest.main()
