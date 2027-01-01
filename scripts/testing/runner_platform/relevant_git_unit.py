"""Separate exact40 normal unit domain; no alternate resolver166 protocol."""

from pathlib import Path
import sys
import unittest

from . import normal_unit as normal
from .collection_admission import admission
from .collection_contract import host_os
from .collection_join import candidate_source
from .common import InventoryError, OS, read_json
from .inventory import build_inventory, validate_policy
from .reporter import candidates

FILE = normal.SDK + 'test_relevant_git_scope.py'
CLASSES = {'RealGitFixtures': 28, 'PureUnitDoubles': 12}
ALIAS_FILES = {normal.SDK + 'test_git_alias_proof.py': {'AliasProofTests': 16, 'AliasSchemaTests': 6, 'AliasAuthorityRegressionTests': 4},
               normal.SDK + 'test_msrv_git_alias_join.py': {'AliasJoinTests': 10, 'AliasCallEdgeRegressionTests': 6}}
ALIAS_PORTABLE = {'test_existing_files_maps_remain_strict_regular',
                  'test_serialization_adds_no_generic_receipt_recursion_edge',
                  'test_old_plan_capture_receipt_and_registry_contracts_unchanged',
                  'test_normal_required_pairs_and_subtests_complete'}


def is_sdk_alias(source):
    return source.split('::')[0] in ALIAS_FILES


def split_sdk_alias(inventory, policy, suite, root, system):
    plans = []
    for file, classes in ALIAS_FILES.items():
        plan, inventory, policy, suite = _partition(inventory, policy, suite, root, system, file, classes)
        plans.append(plan)
    pairs = sorted(pair for plan in plans for pair in plan['required_pairs'])
    domain = {source for source, _system in pairs}
    for source in domain:
        _file, definition = source.split('::')
        owner, method = definition.split('.')
        portable = owner == 'AliasSchemaTests' or owner == 'AliasJoinTests' and method in ALIAS_PORTABLE
        systems = ['linux', 'macos', 'windows'] if portable else ['macos']
        if [os_name for identifier, os_name in pairs if identifier == source] != systems:
            raise InventoryError('SDK alias exact portable/real OS policy differs')
    original = {source for source in domain if source.split('::')[1].split('.')[0] in
                {'AliasProofTests', 'AliasSchemaTests', 'AliasJoinTests'}}
    if (len(original) != 32 or sum(source in original for source, _system in pairs) != 52 or
            len(domain) != 42 or len(pairs) != 62):
        raise InventoryError('SDK alias original32/52 or extended42/62 domain differs')
    combined = dict(host_os=system, required_pairs=pairs,
                    selected=sorted(source for plan in plans for source in plan['selected']),
                    not_required=sorted(source for plan in plans for source in plan['not_required']),
                    runtime_to_source={key: value for plan in plans for key, value in plan['runtime_to_source'].items()},
                    subtest_cases={key: value for plan in plans for key, value in plan['subtest_cases'].items()},
                    subtest_obligations={key: value for plan in plans for key, value in plan['subtest_obligations'].items()},
                    new_suite=unittest.TestSuite(case for plan in plans for case in normal.flatten(plan['new_suite'])))
    return combined, inventory, policy, suite


def sdk_alias_child(root, output, system):
    inventory = build_inventory(root)
    policy = read_json(root / normal.POLICY)
    inv = dict(inventory, rows=[row for row in inventory['rows'] if is_sdk_alias(row['source_id'])])
    pol = dict(policy, sources={source: entry for source, entry in policy['sources'].items() if is_sdk_alias(source)})
    suite = unittest.TestSuite(normal.discover(root, Path(file).name) for file in ALIAS_FILES)
    plan, *_rest = split_sdk_alias(inv, pol, suite, root, system)
    record = normal.run_selected(plan, plan['new_suite'], output, kind='sdk-git-alias-unit-only')
    verify_sdk_alias_record(plan, record)
    return record


def verify_sdk_alias_record(plan, record):
    verify_record(plan, record)
    started = [runtime for runtime, source in plan['runtime_to_source'].items() if source in plan['selected']]
    if (sorted(record.get('started', [])) != sorted(started) or
            len(set(record.get('started', []))) != len(started) or
            record.get('subtest_binding_complete') is not True or
            record.get('pending_subtest_obligations') != [] or
            record.get('native') is not False or record.get('e2e') is not False or
            record.get('kind') != 'sdk-git-alias-unit-only'):
        raise InventoryError('SDK alias runtime ID/binding/evidence contract differs')
    events = record.get('subtests')
    if type(events) is not list or any(event.get('success') is not True or
            plan['runtime_to_source'].get(event.get('id')) not in plan['selected'] for event in events):
        raise InventoryError('SDK alias unknown/failed runtime subTest')
    if normal.subtest_evidence(plan, events, record.get('dynamic_groups', [])):
        raise InventoryError('SDK alias explicit subTest binding pending')


def launch_sdk_alias(root, directory, system):
    return normal.launch_bounded(root, directory, system, 'runner_platform.relevant_git_unit',
                                 '--sdk-alias-child', 'sdk-alias-result.json')


def is_relevant(source):
    return source.split('::')[0] == FILE


def split(inventory, policy, suite, root, system):
    alias = None
    if any(is_sdk_alias(row['source_id']) for row in inventory['rows']):
        alias, inventory, policy, suite = split_sdk_alias(inventory, policy, suite, root, system)
    plan, remaining, assignments, remainder = _partition(inventory, policy, suite, root, system, FILE, CLASSES)
    if alias is not None:
        plan['sdk_alias'] = alias
    return plan, remaining, assignments, remainder


def _split_builder(inventory, policy, suite, root, system):
    return _partition(inventory, policy, suite, root, system,
                      normal.SDK + 'test_frame_builder.py', {'ReviewSchema': 10, 'Safety': 7})


def _partition(inventory, policy, suite, root, system, file, classes):
    if system not in OS:
        raise InventoryError('unsupported relevant Git unit OS')
    assignments = validate_policy(inventory, policy)
    rows = {row['source_id']: row for row in inventory['rows']}
    observed = candidates(suite, root)
    cases = list(normal.flatten(suite))
    if len(cases) != len(observed):
        raise InventoryError('relevant Git discovery/case count differs')
    ids = [candidate_source(rows, {'mode': 'discover'}, item) for item in observed]
    expected = {source for source, row in rows.items() if row['collection_mode'] == 'discover'}
    if set(ids) != expected or len(set(ids)) != len(ids):
        raise InventoryError('relevant Git full discovery ID union differs')
    runtime = [item['runtime_id'] for item in observed]
    if len(set(runtime)) != len(runtime):
        raise InventoryError('duplicate relevant Git runtime ID')
    domain = {source for source in expected if source.split('::')[0] == file}
    counts = {name: sum(source.split('::')[1].split('.')[0] == name for source in domain)
              for name in classes}
    if len(domain) != sum(classes.values()) or counts != classes:
        raise InventoryError('bounded normal exact class/count domain differs')
    for source, item in zip(ids, observed):
        if source in domain and (item['skipped'] or item['expected_failure']):
            raise InventoryError('relevant Git skip/expectedFailure forbidden')
    selected = sorted(source for source in domain if system in assignments[source]['required_os'])
    plan = dict(host_os=system,
                required_pairs=sorted([source, os_name] for source in domain
                                      for os_name in assignments[source]['required_os']),
                selected=selected, not_required=sorted(domain - set(selected)),
                runtime_to_source=dict(zip(runtime, ids)),
                subtest_cases={source: [case for obligation in assignments[source]['subtest_obligations']
                                       for case in obligation['cases']] for source in selected},
                subtest_obligations={source: assignments[source]['subtest_obligations'] for source in selected})
    plan['new_suite'] = unittest.TestSuite(case for source, case in zip(ids, cases) if source in selected)
    remainder = unittest.TestSuite(case for source, case in zip(ids, cases) if source not in domain)
    remaining_inventory = dict(inventory, rows=[row for row in inventory['rows'] if row['source_id'] not in domain])
    remaining_policy = dict(policy, sources={source: entry for source, entry in assignments.items() if source not in domain})
    return plan, remaining_inventory, remaining_policy, remainder


def verify_record(plan, record):
    if any(record.get(key) != plan[key] for key in ('host_os', 'required_pairs', 'selected', 'not_required')):
        raise InventoryError('relevant Git child/parent plan differs')
    normal.verify_completed(plan, record['completed_pairs'])
    if record.get('success') is not True or record.get('skips') != 0 or record.get('tests_run') != len(plan['selected']):
        raise InventoryError('relevant Git child outcome differs')


def child(root, output, system):
    inventory = build_inventory(root)
    policy = read_json(root / normal.POLICY)
    domain_inventory = dict(inventory, rows=[row for row in inventory['rows'] if is_relevant(row['source_id'])])
    domain_policy = dict(policy, sources={source: entry for source, entry in policy['sources'].items() if is_relevant(source)})
    suite = normal.discover(root, 'test_relevant_git_scope.py')
    plan, _inventory, _policy, _suite = split(domain_inventory, domain_policy, suite, root, system)
    record = normal.run_selected(plan, plan['new_suite'], output, kind='relevant-git-scope-unit-only')
    verify_record(plan, record)
    return record


def launch(root, directory, system):
    return normal.launch_bounded(root, directory, system, 'runner_platform.relevant_git_unit',
                                 '--relevant-git-child', 'relevant-git-result.json')


def main():
    root = Path(__file__).resolve().parents[3]
    if len(sys.argv) != 3 or sys.argv[1] not in {'--relevant-git-child', '--sdk-alias-child'}:
        raise InventoryError('unknown relevant Git unit arguments')
    directory = Path(sys.argv[2]).resolve(strict=True)
    if not directory.is_relative_to(root / 'tmp/acceptance'):
        raise InventoryError('relevant Git output outside ignored acceptance root')
    before = admission(root)
    if sys.argv[1] == '--sdk-alias-child':
        sdk_alias_child(root, directory / 'sdk-alias-result.json', host_os())
    else:
        child(root, directory / 'relevant-git-result.json', host_os())
    if admission(root) != before:
        raise InventoryError('relevant Git source drift')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
