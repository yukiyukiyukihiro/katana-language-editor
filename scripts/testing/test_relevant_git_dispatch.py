"""Split/capture/pair unit regressions, not cross-OS execution evidence."""

import ast
from pathlib import Path
import tempfile
import types
import unittest
from unittest.mock import patch

from runner_platform import normal_unit as normal
from runner_platform import relevant_git_unit as relevant
from runner_platform.common import InventoryError, digest, packed
from runner_platform.inventory import build_inventory
from runner_platform.common import read_json
from test_normal_unit_dispatch import fixture as old_fixture

ROOT = Path(__file__).resolve().parents[2]


def fixture():
    inventory, policy, observed, cases = old_fixture()
    for number in range(40):
        owner = 'PureUnitDoubles' if number < 12 else 'RealGitFixtures'
        name = owner + '.test_case_' + str(number)
        source = relevant.FILE + '::' + name
        runtime = 'git_object_sdk.test_relevant_git_scope.' + name
        inventory['rows'].append(dict(source_id=source, definition_hash='0' * 64,
                                      collection_mode='discover', runtime_aliases=[], subtest_obligations=[]))
        systems = ['linux', 'macos', 'windows'] if number < 8 else ['linux', 'macos']
        policy['sources'][source] = dict(classification='P' if number < 8 else 'X',
                                        required_os=systems, positive_os=systems[:], negative_os=[], subtest_obligations=[])
        observed.append(dict(definition_file=relevant.FILE, definition_qualname=name,
                             definition_hash='0' * 64, method=name.split('.')[1], runtime_id=runtime,
                             skipped=False, expected_failure=False))
        case = unittest.FunctionTestCase(lambda: None)
        case.id = lambda value=runtime: value
        cases.append(case)
    inventory['source_manifest'].append(dict(path=relevant.FILE, sha256='0' * 64))
    inventory['source_manifest'].sort(key=lambda row: row['path'])
    inventory['source_digest'] = digest(packed(inventory['source_manifest']))
    return inventory, policy, observed, cases


class RelevantDispatchTests(unittest.TestCase):
    def setUp(self):
        self.inventory, self.policy, self.observed, self.cases = fixture()

    def split(self, system='macos'):
        with patch.object(relevant, 'candidates', return_value=self.observed):
            return relevant.split(self.inventory, self.policy, self.cases, ROOT, system)

    def record(self, plan):
        return dict(host_os=plan['host_os'], required_pairs=plan['required_pairs'],
                    selected=plan['selected'], not_required=plan['not_required'],
                    completed_pairs=[[source, plan['host_os']] for source in plan['selected']],
                    success=True, skips=0, tests_run=len(plan['selected']))

    def test_split_preserves_old166_and_old_suite(self):
        plan, inventory, policy, suite = self.split()
        self.assertEqual(len(plan['selected']), 40)
        self.assertEqual(len(inventory['rows']), 167)
        self.assertEqual(list(suite), self.cases[:167])
        with patch.object(normal, 'candidates', return_value=self.observed[:167]):
            old = normal.dispatch(inventory, policy, suite, ROOT, 'macos')
        self.assertEqual(len(old['selected']), 166)
        self.assertEqual(len(old['required_pairs']), 425)
        self.assertEqual(list(old['old_suite']), self.cases[166:167])

    def test_windows_plan_is_eight_not_forty(self):
        plan, *_rest = self.split('windows')
        self.assertEqual(len(plan['selected']), 8)
        self.assertEqual(len(plan['not_required']), 32)
        self.assertEqual(len(plan['required_pairs']), 88)
        self.assertEqual(list(plan['new_suite']), self.cases[167:175])

    def test_missing_id_rejected(self):
        self.observed.pop()
        with self.assertRaises(InventoryError):
            self.split()

    def test_duplicate_id_rejected(self):
        self.observed[-1] = self.observed[-2]
        with self.assertRaises(InventoryError):
            self.split()

    def test_unsupported_os_rejected(self):
        with self.assertRaises(InventoryError):
            self.split('freebsd')

    def test_wrong_class_count_rejected(self):
        source = self.inventory['rows'][-1]['source_id']
        new = source.replace('RealGitFixtures', 'PureUnitDoubles')
        self.inventory['rows'][-1]['source_id'] = new
        self.policy['sources'][new] = self.policy['sources'].pop(source)
        self.observed[-1]['definition_qualname'] = new.split('::')[1]
        with self.assertRaises(InventoryError):
            self.split()

    def test_skip_rejected(self):
        self.observed[-1]['skipped'] = True
        with self.assertRaises(InventoryError):
            self.split()

    def test_expected_failure_rejected(self):
        self.observed[-1]['expected_failure'] = True
        with self.assertRaises(InventoryError):
            self.split()

    def test_exact_pairs_pass(self):
        plan, *_rest = self.split()
        relevant.verify_record(plan, self.record(plan))

    def test_missing_pair_rejected(self):
        plan, *_rest = self.split()
        record = self.record(plan)
        record['completed_pairs'].pop()
        with self.assertRaises(InventoryError):
            relevant.verify_record(plan, record)

    def test_duplicate_pair_rejected(self):
        plan, *_rest = self.split()
        record = self.record(plan)
        record['completed_pairs'].append(record['completed_pairs'][0])
        with self.assertRaises(InventoryError):
            relevant.verify_record(plan, record)

    def test_foreign_pair_is_not_pass(self):
        plan, *_rest = self.split('windows')
        record = self.record(plan)
        record['completed_pairs'][0][1] = 'linux'
        with self.assertRaises(InventoryError):
            relevant.verify_record(plan, record)

    def test_failed_child_rejected(self):
        plan, *_rest = self.split()
        record = self.record(plan)
        record['success'] = False
        with self.assertRaises(InventoryError):
            relevant.verify_record(plan, record)

    def test_capture_identity_failure_never_launches(self):
        with tempfile.TemporaryDirectory() as directory:
            with patch.object(Path, 'read_bytes', return_value=b'tampered'), patch.object(normal.subprocess, 'run') as launch:
                with self.assertRaisesRegex(InventoryError, 'identity'):
                    relevant.launch(ROOT, Path(directory), 'macos')
            launch.assert_not_called()

    def test_capture_failure_propagates(self):
        with tempfile.TemporaryDirectory() as directory:
            with patch.object(normal.subprocess, 'run', return_value=types.SimpleNamespace(returncode=124)):
                with self.assertRaisesRegex(InventoryError, '124'):
                    relevant.launch(ROOT, Path(directory), 'linux')

    def test_windows_launcher_never_reads_posix_capture(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            (output / 'relevant-git-result.json').write_bytes(packed({'unit_only': True}))
            with patch.object(normal.subprocess, 'Popen', return_value=types.SimpleNamespace(wait=lambda **kwargs: 0)), \
                    patch.object(normal.subprocess, 'run', side_effect=AssertionError('POSIX branch')):
                self.assertEqual(relevant.launch(ROOT, output, 'windows'), {'unit_only': True})

    def test_builder_durable_root_and_ignored_output_are_separate(self):
        from git_object_sdk import resolver_frame_builder as builder
        self.assertEqual(builder.ROOT, ROOT)
        self.assertEqual(builder.BASE, ROOT / 'tmp/acceptance/resolver-frame-builder-v1')
        self.assertNotEqual(builder.BASE, Path(builder.__file__).parent)
        syntax = ast.parse(Path(builder.__file__).read_bytes())
        calls = [node for node in ast.walk(syntax) if isinstance(node, ast.Call)
                 and isinstance(node.func, ast.Attribute) and node.func.attr == 'git_inventory']
        self.assertEqual(len(calls), 3)
        self.assertTrue(all(len(node.args) == 1 for node in calls))

    def builder_plan(self, system):
        file = normal.SDK + 'test_frame_builder.py'
        inventory = build_inventory(ROOT)
        policy = read_json(ROOT / normal.POLICY)
        inventory['rows'] = [row for row in inventory['rows'] if row['source_id'].split('::')[0] == file]
        policy['sources'] = {source: entry for source, entry in policy['sources'].items() if source.split('::')[0] == file}
        suite = normal.discover(ROOT, 'test_frame_builder.py')
        return relevant._split_builder(inventory, policy, suite, ROOT, system)[0]

    def test_builder_windows_plan_excludes_posix_and_actual_tools(self):
        plan = self.builder_plan('windows')
        self.assertEqual(len(plan['selected']), 13)
        self.assertEqual(len(plan['not_required']), 4)
        self.assertEqual(len(plan['required_pairs']), 46)
        self.assertTrue(all('test_real_tool_descriptors' not in source for source in plan['selected']))

    def test_builder_macos_plan_retains_all_original_seventeen(self):
        plan = self.builder_plan('macos')
        self.assertEqual(len(plan['selected']), 17)
        self.assertEqual(plan['not_required'], [])

    def test_new_normal_modules_have_no_import_time_audit_resource_or_fixture(self):
        sdk = ROOT / normal.SDK
        for name in ('test_relevant_git_scope.py', 'test_frame_builder.py'):
            tree = ast.parse((sdk / name).read_bytes())
            top = [node for node in tree.body if not isinstance(node, (ast.FunctionDef, ast.ClassDef))]
            names = [node for statement in top for node in ast.walk(statement)]
            self.assertFalse(any(isinstance(node, ast.Import) and any(item.name == 'resource' for item in node.names) for node in names))
            self.assertFalse(any(isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute)
                                 and node.func.attr in {'addaudithook', 'mkdir', 'mkdtemp', 'TemporaryDirectory'} for node in names))


if __name__ == '__main__':
    unittest.main()
