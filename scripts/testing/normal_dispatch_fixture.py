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


class NormalDispatchFixture:
    def setUp(self):
        self.inventory, self.policy, self.observed, self.cases = fixture()

    def plan(self, system='macos'):
        with patch.object(normal, 'candidates', return_value=self.observed):
            return normal.dispatch(self.inventory, self.policy, self.cases, ROOT, system)

    def assert_posix_cap_api_failure_prevents_exec(self):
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

    def assert_posix_setup_keeps_every_original_cap_before_exec(self):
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

    def assert_windows_timeout_kills_and_reaps_only_own_child(self):
        with tempfile.TemporaryDirectory() as temporary:
            process = unittest.mock.Mock()
            process.wait.side_effect = [subprocess.TimeoutExpired('unit', 180), 0]
            with patch.object(normal.subprocess, 'Popen', return_value=process):
                with self.assertRaisesRegex(InventoryError, '124'):
                    normal.launch_resolver(ROOT, Path(temporary), 'windows')
            process.kill.assert_called_once_with()
            self.assertEqual(process.wait.call_count, 2)
            self.assertEqual(process.wait.call_args_list, [unittest.mock.call(timeout=180), unittest.mock.call()])
