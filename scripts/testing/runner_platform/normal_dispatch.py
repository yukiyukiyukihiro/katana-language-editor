"""Normal-unit discovery and OS assignment."""

import unittest

from .collection_join import candidate_source
from .common import InventoryError, OS
from .inventory import validate_policy
from .reporter import candidates as default_candidates

SDK = 'scripts/testing/git_object_sdk/'
FILES = {SDK + 'test_resolver_guard.py', SDK + 'test_resolver_capture_io.py', SDK + 'test_resolver_zexpiry.py'}
POLICY = 'scripts/testing/runner_platform/policy.json'


def is_resolver(source):
    return source.split('::')[0] in FILES


def flatten(suite):
    for part in suite:
        if type(part) is unittest.TestSuite:
            yield from flatten(part)
        else:
            yield part


def dispatch(inventory, policy, suite, root, system, candidates_fn=default_candidates):
    if system not in OS:
        raise InventoryError('unsupported normal unit OS')
    assignments = validate_policy(inventory, policy)
    rows = {row['source_id']: row for row in inventory['rows']}
    observed = candidates_fn(suite, root)
    ids, runtime = [], set()
    for item in observed:
        source = candidate_source(rows, {'mode': 'discover'}, item)
        if source in ids or item['runtime_id'] in runtime:
            raise InventoryError('duplicate normal discovery ID')
        if is_resolver(source) and (item['skipped'] or item['expected_failure']):
            raise InventoryError('resolver skip/expectedFailure forbidden')
        ids.append(source)
        runtime.add(item['runtime_id'])
    expected = {source for source, row in rows.items() if row['collection_mode'] == 'discover'}
    if set(ids) != expected:
        raise InventoryError('normal discovery/inventory ID union differs')
    new = {source for source in expected if is_resolver(source)}
    if len(new) != 166 or {source.split('::')[0] for source in new} != FILES:
        raise InventoryError('resolver exact166 domain differs')
    pairs = sorted([source, system] for source in new for system in assignments[source]['required_os'])
    selected = sorted(source for source in new if system in assignments[source]['required_os'])
    old_cases, new_cases = [], []
    for source, case in zip(ids, flatten(suite)):
        if source not in new:
            old_cases.append(case)
        elif source in selected:
            new_cases.append(case)
    return dict(host_os=system, required_pairs=pairs, selected=selected,
                not_required=sorted(new - set(selected)),
                old_discovered=[source for source in ids if source not in new],
                old_suite=unittest.TestSuite(old_cases), new_suite=unittest.TestSuite(new_cases),
                subtest_cases={source: [case for obligation in assignments[source]['subtest_obligations']
                                       for case in obligation['cases']] for source in selected},
                subtest_obligations={source: assignments[source]['subtest_obligations'] for source in selected},
                runtime_to_source={item['runtime_id']: source for item, source in zip(observed, ids)})


def discover(root, pattern):
    loader = unittest.TestLoader()
    suite = loader.discover(str(root / 'scripts/testing'), pattern=pattern,
                            top_level_dir=str(root / 'scripts/testing'))
    if loader.errors:
        raise InventoryError('normal discovery import failure: ' + repr(loader.errors))
    return suite
