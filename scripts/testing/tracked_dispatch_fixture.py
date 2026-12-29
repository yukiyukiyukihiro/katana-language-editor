from pathlib import Path
import unittest
from unittest.mock import patch
from runner_platform import relevant_git_unit as relevant
from runner_platform import tracked_link_unit as tracked
from runner_platform.common import digest, packed
from relevant_dispatch_fixture import fixture as existing_fixture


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


class TrackedDispatchFixture:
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
