"""Pure unit checks for the bounded cleanup dispatcher."""

from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from runner_platform import relevant_git_unit as relevant
from runner_platform import storybook_cleanup_unit as cleanup
from runner_platform.common import InventoryError, digest, packed
from test_relevant_git_dispatch import fixture as existing_fixture

ROOT = Path(__file__).resolve().parents[2]


class StorybookCleanupDomainTests(unittest.TestCase):
    def setUp(self):
        self.inventory, self.policy, self.observed, self.cases = existing_fixture()
        self.old_cases = list(self.cases)
        for source in sorted(cleanup.DOMAIN):
            name = source.split('::')[1]
            runtime = 'test_storybook_artifact_cleanup.' + name
            self.inventory['rows'].append(dict(source_id=source, definition_hash='0' * 64,
                collection_mode='discover', runtime_aliases=[], subtest_obligations=[]))
            self.policy['sources'][source] = dict(classification='X', required_os=['linux', 'macos'],
                positive_os=['linux', 'macos'], negative_os=[], subtest_obligations=[])
            self.observed.append(dict(definition_file=cleanup.FILE, definition_qualname=name,
                definition_hash='0' * 64, method=name.split('.')[1], runtime_id=runtime,
                skipped=False, expected_failure=False))
            case = unittest.FunctionTestCase(self.forbidden_body)
            case.id = lambda value=runtime: value
            self.cases.append(case)
        self.inventory['source_manifest'].append(dict(path=cleanup.FILE, sha256='0' * 64))
        self.inventory['source_manifest'].sort(key=lambda row: row['path'])
        self.inventory['source_digest'] = digest(packed(self.inventory['source_manifest']))

    def forbidden_body(self):
        raise AssertionError('POSIX body invoked')

    def split(self, system='macos'):
        with patch.object(relevant, 'candidates', return_value=self.observed):
            return cleanup.split(self.inventory, self.policy, self.cases, ROOT, system)

    def test_exact9_and_old_cases_unchanged(self):
        plan, inventory, policy, suite = self.split()
        self.assertEqual(set(plan['selected']), cleanup.DOMAIN)
        self.assertEqual(len(plan['required_pairs']), 18)
        self.assertEqual(list(suite), self.old_cases)
        self.assertFalse(cleanup.DOMAIN & {row['source_id'] for row in inventory['rows']})
        self.assertFalse(cleanup.DOMAIN & set(policy['sources']))

    def test_missing_domain_rejected(self):
        self.inventory['rows'].pop()
        with self.assertRaises(InventoryError):
            self.split()

    def test_extra_domain_rejected(self):
        self.inventory['rows'].append(dict(self.inventory['rows'][-1], source_id=cleanup.FILE + '::Foreign.test_extra'))
        with self.assertRaises(InventoryError):
            self.split()

    def test_wrong_policy_rejected(self):
        self.policy['sources'][next(iter(cleanup.DOMAIN))]['required_os'] = ['linux', 'macos', 'windows']
        with self.assertRaises(InventoryError):
            self.split()

    def test_missing_discovery_rejected(self):
        self.observed.pop()
        with self.assertRaises(InventoryError):
            self.split()

    def test_windows_not_required_without_body(self):
        plan, _, _, suite = self.split('windows')
        self.assertEqual(plan['selected'], [])
        self.assertEqual(set(plan['not_required']), cleanup.DOMAIN)
        self.assertEqual(list(suite), self.old_cases)
        with tempfile.TemporaryDirectory() as directory:
            record = cleanup.run_domain(plan, Path(directory) / 'result.json', 'windows')
        self.assertEqual(record['kind'], 'storybook-cleanup-not-required')
        self.assertEqual(record['tests_run'], 0)
        self.assertEqual(record['completed_pairs'], [])
        self.assertEqual(record['skips'], 0)

    def test_wrong_host_rejected(self):
        plan, *_ = self.split()
        with self.assertRaises(InventoryError):
            cleanup.run_domain(plan, ROOT / 'unused', 'windows')
