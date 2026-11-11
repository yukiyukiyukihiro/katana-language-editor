"""Bounded dispatcher unit regressions, not real Git or cross-OS evidence."""

import ast
import contextlib
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

from runner_platform import normal_unit as normal
from runner_platform import relevant_git_unit as relevant
from runner_platform import storybook_cleanup_unit as cleanup
from runner_platform import tracked_link_unit as tracked
from runner_platform.common import InventoryError, digest, packed
from test_relevant_git_dispatch import fixture as existing_fixture

ROOT = Path(__file__).resolve().parents[2]


def fixture():
    inventory, policy, observed, cases = existing_fixture()
    for number in range(23):
        name = 'TrackedLinkFixtures.test_case_' + str(number)
        source = tracked.FILE + '::' + name
        runtime = 'git_object_sdk.test_tracked_links.' + name
        inventory['rows'].append(dict(source_id=source, definition_hash='0' * 64,
            collection_mode='discover', runtime_aliases=[], subtest_obligations=[]))
        policy['sources'][source] = dict(classification='X', required_os=['linux', 'macos'],
            positive_os=['linux', 'macos'], negative_os=[], subtest_obligations=[])
        observed.append(dict(definition_file=tracked.FILE, definition_qualname=name,
            definition_hash='0' * 64, method=name.split('.')[1], runtime_id=runtime,
            skipped=False, expected_failure=False))
        case = unittest.FunctionTestCase(lambda: None)
        case.id = lambda value=runtime: value
        cases.append(case)
    inventory['source_manifest'].append(dict(path=tracked.FILE, sha256='0' * 64))
    inventory['source_manifest'].sort(key=lambda row: row['path'])
    inventory['source_digest'] = digest(packed(inventory['source_manifest']))
    return inventory, policy, observed, cases


class TrackedDispatchTests(unittest.TestCase):
    def setUp(self):
        self.inventory, self.policy, self.observed, self.cases = fixture()

    def split(self, system='macos'):
        definitions = {'TrackedLinkFixtures.test_case_' + str(number) for number in range(23)}
        with patch.object(relevant, 'candidates', return_value=self.observed), \
                patch.object(tracked, 'domain', return_value=definitions):
            return tracked.split(self.inventory, self.policy, self.cases, ROOT, system)

    def record(self, plan):
        return dict(host_os=plan['host_os'], required_pairs=plan['required_pairs'],
            selected=plan['selected'], not_required=plan['not_required'], success=True,
            skips=0, tests_run=len(plan['selected']),
            completed_pairs=[[source, plan['host_os']] for source in plan['selected']])

    def test_exact23_x_lm_preserves_old_domains(self):
        plan, inventory, policy, suite = self.split()
        self.assertEqual(len(plan['selected']), 23)
        self.assertEqual(len(plan['required_pairs']), 46)
        self.assertEqual(list(suite), self.cases[:-23])
        with patch.object(relevant, 'candidates', return_value=self.observed[:-23]):
            old40, inventory, policy, suite = relevant.split(inventory, policy, suite, ROOT, 'macos')
        with patch.object(normal, 'candidates', return_value=self.observed[:167]):
            old = normal.dispatch(inventory, policy, suite, ROOT, 'macos')
        self.assertEqual((len(old40['selected']), len(old40['required_pairs'])), (40, 88))
        self.assertEqual((len(old['selected']), len(old['required_pairs'])), (166, 425))

    def test_windows_all23_not_required(self):
        plan, *_rest = self.split('windows')
        self.assertEqual(plan['selected'], [])
        self.assertEqual(len(plan['not_required']), 23)
        self.assertEqual(len(plan['required_pairs']), 46)
        self.assertEqual(list(plan['new_suite']), [])

    def test_missing_id_rejected(self):
        self.observed.pop()
        with self.assertRaises(InventoryError):
            self.split()

    def test_extra_id_rejected(self):
        self.observed.append(dict(self.observed[-1], definition_qualname='TrackedLinkFixtures.test_extra'))
        with self.assertRaises(InventoryError):
            self.split()

    def test_duplicate_id_rejected(self):
        self.observed[-1] = self.observed[-2]
        with self.assertRaises(InventoryError):
            self.split()

    def test_wrong_exact_count_rejected(self):
        self.inventory['rows'][-1]['source_id'] = self.inventory['rows'][-1]['source_id'].replace('TrackedLinkFixtures', 'Foreign')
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

    def test_policy_domain_cannot_be_widened(self):
        self.policy['sources'][self.inventory['rows'][-1]['source_id']]['classification'] = 'P'
        with self.assertRaises(InventoryError):
            self.split()

    def test_added_definition_is_selected_not_discarded(self):
        source = tracked.FILE + '::TrackedLinkFixtures.test_added_fixed_definition'
        row = dict(self.inventory['rows'][-1], source_id=source)
        self.inventory['rows'].append(row)
        self.policy['sources'][source] = dict(self.policy['sources'][self.inventory['rows'][-2]['source_id']])
        runtime = 'git_object_sdk.test_tracked_links.TrackedLinkFixtures.test_added_fixed_definition'
        self.observed.append(dict(self.observed[-1], runtime_id=runtime,
                                  definition_qualname='TrackedLinkFixtures.test_added_fixed_definition',
                                  method='test_added_fixed_definition'))
        case = unittest.FunctionTestCase(lambda: None)
        case.id = lambda: runtime
        self.cases.append(case)
        definitions = {item['source_id'].split('::')[1] for item in self.inventory['rows']
                       if item['source_id'].split('::')[0] == tracked.FILE}
        with patch.object(tracked, 'domain', return_value=definitions), \
                patch.object(relevant, 'candidates', return_value=self.observed):
            plan, *_rest = tracked.split(self.inventory, self.policy, self.cases, ROOT, 'macos')
        self.assertEqual(len(plan['selected']), 24)
        self.assertEqual(len(plan['required_pairs']), 48)
        self.assertIn(source, plan['selected'])

    def test_sealed_domain_tamper_rejected(self):
        with patch.object(Path, 'read_bytes', return_value=b'tampered'):
            with self.assertRaisesRegex(InventoryError, 'sealed domain bytes'):
                tracked.domain(ROOT)

    def test_completed_pairs_exact(self):
        plan, *_rest = self.split()
        relevant.verify_record(plan, self.record(plan))

    def test_completed_missing_extra_duplicate_foreign_rejected(self):
        plan, *_rest = self.split()
        for kind in ('missing', 'extra', 'duplicate', 'foreign'):
            with self.subTest(kind=kind):
                record = self.record(plan)
                pairs = record['completed_pairs']
                if kind == 'missing':
                    pairs.pop()
                elif kind == 'extra':
                    pairs.append(['foreign', 'macos'])
                elif kind == 'duplicate':
                    pairs.append(pairs[0])
                else:
                    pairs[0][1] = 'windows'
                with self.assertRaises(InventoryError):
                    relevant.verify_record(plan, record)

    def test_skip_result_rejected(self):
        plan, *_rest = self.split()
        record = self.record(plan)
        record['skips'] = 1
        with self.assertRaises(InventoryError):
            relevant.verify_record(plan, record)

    def test_windows_child_refuses_before_discovery(self):
        with patch.object(normal, 'discover', side_effect=AssertionError('discovery')):
            with self.assertRaises(InventoryError):
                tracked.child(ROOT, ROOT / 'unused', 'windows')

    def test_windows_launcher_refuses_before_posix_capture(self):
        with patch.object(normal, 'launch_bounded', side_effect=AssertionError('POSIX launch')):
            with self.assertRaises(InventoryError):
                tracked.launch(ROOT, ROOT / 'unused', 'windows')

    def test_windows_main_domain_records_not_required_without_launch(self):
        plan, *_rest = self.split('windows')
        with tempfile.TemporaryDirectory() as directory:
            with patch.object(tracked, 'launch', side_effect=AssertionError('launch')):
                record = tracked.run_domain(ROOT, Path(directory), 'windows', plan)
        self.assertEqual(record['tests_run'], 0)
        self.assertEqual(record['completed_pairs'], [])
        self.assertEqual(len(record['not_required']), 23)

    def test_posix_domain_launch_and_pair_verification(self):
        plan, *_rest = self.split()
        with patch.object(tracked, 'launch', return_value=self.record(plan)) as launch:
            tracked.run_domain(ROOT, ROOT / 'unused', 'macos', plan)
        launch.assert_called_once_with(ROOT, ROOT / 'unused', 'macos')

    def test_posix_launch_uses_independent_module_and_result(self):
        with patch.object(normal, 'launch_bounded', return_value={'unit': True}) as launch:
            self.assertEqual(tracked.launch(ROOT, ROOT / 'unused', 'linux'), {'unit': True})
        launch.assert_called_once_with(ROOT, ROOT / 'unused', 'linux', 'runner_platform.tracked_link_unit',
                                       '--tracked-link-child', 'tracked-link-result.json')

    def test_windows_foreign_plan_refused_before_body(self):
        plan, *_rest = self.split()
        with patch.object(normal, 'run_selected', side_effect=AssertionError('body')):
            with self.assertRaises(InventoryError):
                tracked.run_domain(ROOT, ROOT / 'unused', 'windows', plan)

    def test_real_main_connects_new_domain(self):
        tree = ast.parse(Path(normal.__file__).read_bytes())
        main = next(node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name == 'main')
        calls = [node for node in ast.walk(main) if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute)
                 and isinstance(node.func.value, ast.Name) and node.func.value.id == 'tracked']
        self.assertEqual(sorted(node.func.attr for node in calls), ['run_domain', 'split'])
        run = next(node for node in calls if node.func.attr == 'run_domain')
        self.assertEqual([node.id for node in run.args], ['root', 'tracked_directory', 'system', 'tracked_plan'])

    def test_real_main_routes_sealed_plan_on_posix_and_windows(self):
        for system in ('macos', 'windows'):
            with self.subTest(system=system), tempfile.TemporaryDirectory() as directory, contextlib.ExitStack() as stack:
                plan = dict(host_os=system, required_pairs=[], selected=[], not_required=[],
                    new_suite=unittest.TestSuite(), old_suite=unittest.TestSuite(),
                    runtime_to_source={}, subtest_cases={})
                record = dict(host_os=system, required_pairs=[], selected=[], not_required=[],
                    completed_pairs=[], success=True, skips=0, tests_run=0)
                new = dict(plan, sealed_marker='new domain plan')
                for target, name, value in ((normal, 'admission', []), (normal, 'host_os', system),
                        (normal, 'build_inventory', self.inventory), (normal, 'read_json', self.policy),
                        (normal, 'discover', unittest.TestSuite()),
                        (tracked, 'split', (new, self.inventory, self.policy, unittest.TestSuite())),
                        (relevant, 'split', (plan, self.inventory, self.policy, unittest.TestSuite())),
                        (relevant, '_split_builder', (plan, self.inventory, self.policy, unittest.TestSuite())),
                        (cleanup, 'split', (plan, self.inventory, self.policy, unittest.TestSuite())),
                        (cleanup, 'run_domain', record),
                        (normal, 'dispatch', plan), (normal, 'run_selected', record),
                        (normal, 'launch_resolver', record), (relevant, 'launch', record),
                        (normal.tempfile, 'mkdtemp', directory)):
                    stack.enter_context(patch.object(target, name, return_value=value))
                stack.enter_context(patch.object(sys, 'argv', ['normal-unit']))
                route = stack.enter_context(patch.object(tracked, 'run_domain', return_value=record))
                self.assertEqual(normal.main(), 0)
                route.assert_called_once_with(ROOT, Path(directory), system, new)

    def test_discovery_no_fixture_resource_audit_or_inherited_tests(self):
        tree = ast.parse((ROOT / tracked.FILE).read_bytes())
        owners = [node for node in tree.body if isinstance(node, ast.ClassDef)]
        self.assertTrue(all(ast.unparse(owner.bases[0]) == 'unittest.TestCase' for owner in owners))
        definitions = {owner.name + '.' + node.name for owner in owners for node in owner.body
                       if isinstance(node, ast.FunctionDef) and node.name.startswith('test_')}
        self.assertEqual(definitions, tracked.domain(ROOT))
        top = [node for node in tree.body if not isinstance(node, (ast.FunctionDef, ast.ClassDef))]
        self.assertFalse(any(isinstance(node, ast.Import) and any(item.name == 'resource' for item in node.names)
                             for statement in top for node in ast.walk(statement)))
        self.assertFalse(any(isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute)
                             and node.func.attr in {'addaudithook', 'mkdir', 'mkdtemp', 'TemporaryDirectory'}
                             for statement in top for node in ast.walk(statement)))


if __name__ == '__main__':
    unittest.main()
