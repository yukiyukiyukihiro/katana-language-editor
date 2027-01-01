from pathlib import Path
import unittest
from unittest.mock import patch
from runner_platform import relevant_git_unit as relevant
from runner_platform.common import digest, packed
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


class RelevantDispatchFixture:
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
