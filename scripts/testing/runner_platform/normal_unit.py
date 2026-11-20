"""Ordinary discovery unchanged outside the explicitly bounded resolver domain."""

import ast
import inspect
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from .collection_admission import admission
from .collection_contract import host_os
from .collection_join import candidate_source
from .common import InventoryError, OS, digest, packed, read_json
from .inventory import build_inventory, validate_policy
from .reporter import candidates
from .subtests import _jsonable

SDK = 'scripts/testing/git_object_sdk/'
FILES = {SDK + 'test_resolver_guard.py', SDK + 'test_resolver_capture_io.py',
         SDK + 'test_resolver_zexpiry.py'}
POLICY = 'scripts/testing/runner_platform/policy.json'
CAPTURE = 'scripts/testing/runner_platform/resources/resolver-capture.data'
CAPTURE_SHA = '6a0e0dd511bab48dfd8c849158b9f8499710ee70898679a2be4fd6916a37f53b'
SUBTEST_BINDINGS = 'scripts/testing/runner_platform/resources/normal-subtest-bindings.json'


def is_resolver(source):
    return source.split('::')[0] in FILES


def flatten(suite):
    for part in suite:
        if type(part) is unittest.TestSuite:
            yield from flatten(part)
        else:
            yield part


def dispatch(inventory, policy, suite, root, system):
    if system not in OS:
        raise InventoryError('unsupported normal unit OS')
    assignments = validate_policy(inventory, policy)
    rows = {row['source_id']: row for row in inventory['rows']}
    observed = candidates(suite, root)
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
    not_required = sorted(source for source in new if source not in selected)
    old_cases, new_cases = [], []
    for source, case in zip(ids, flatten(suite)):
        if source not in new:
            old_cases.append(case)
        elif source in selected:
            new_cases.append(case)
    return dict(host_os=system, required_pairs=pairs, selected=selected,
                not_required=not_required, old_discovered=[source for source in ids if source not in new],
                old_suite=unittest.TestSuite(old_cases), new_suite=unittest.TestSuite(new_cases),
                subtest_cases={source: [case for obligation in assignments[source]['subtest_obligations']
                                       for case in obligation['cases']] for source in selected},
                subtest_obligations={source: assignments[source]['subtest_obligations'] for source in selected},
                runtime_to_source={item['runtime_id']: source for item, source in zip(observed, ids)})


def verify_completed(plan, completed):
    expected = [[source, plan['host_os']] for source in plan['selected']]
    if sorted(completed) != sorted(expected) or len({tuple(pair) for pair in completed}) != len(completed):
        raise InventoryError('incomplete/duplicate/unknown resolver completed pair')


class PairResult(unittest.TextTestResult):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        self.completed = []
        self.started_ids = []
        self.subtests = []
        self.dynamic_groups = []
        self._dynamic_keys = {}

    def startTest(self, test):
        self.started_ids.append(test.id())
        super().startTest(test)

    def addSuccess(self, test):
        self.completed.append(test.id())
        super().addSuccess(test)

    def addSubTest(self, test, subtest, error):
        event = dict(id=test.id(), parameters=normal_parameters(dict(subtest.params)), success=error is None)
        self.bind_git_member(test, subtest, event)
        self.subtests.append(event)
        super().addSubTest(test, subtest, error)

    def bind_git_member(self, test, subtest, event):
        root = Path(__file__).resolve().parents[3]
        file = Path(inspect.getfile(type(test))).resolve()
        if not file.is_relative_to(root):
            return
        source = file.relative_to(root).as_posix() + '::' + type(test).__name__ + '.' + test._testMethodName
        binding = read_json(root / SUBTEST_BINDINGS)['sources'].get(source, {})
        rules = binding.get('dynamic', [])
        rule = next((rule for rule in rules if rule['parameter'] in subtest.params), None)
        if rule is None:
            return
        if binding['source_sha256'] != digest(file.read_bytes()):
            raise InventoryError('dynamic member source differs')
        frame = inspect.currentframe().f_back
        while frame is not None and not (frame.f_code.co_filename == str(file) and frame.f_code.co_name == rule['function']):
            frame = frame.f_back
        if frame is None:
            raise InventoryError('dynamic member call edge absent')
        caller = frame if rule['function'] == test._testMethodName else frame.f_back
        if caller.f_code.co_name != test._testMethodName or caller.f_locals.get('self') is not test:
            raise InventoryError('dynamic member caller differs')
        tree = ast.parse(file.read_bytes())
        owner = next(n for n in tree.body if isinstance(n, ast.ClassDef) and n.name == type(test).__name__)
        contexts = {n.name: digest(ast.dump(n, include_attributes=False).encode()) for n in owner.body if isinstance(n, ast.FunctionDef)}
        if contexts[rule['function']] != rule['context_sha256'] or contexts[test._testMethodName] != binding['caller_context_sha256']:
            raise InventoryError('dynamic member context differs')
        fixture = frame.f_locals['f']
        scratch = frame.f_globals['RUN'] / 'scratch'
        if fixture.path.parent != scratch or fixture.path.is_symlink() or not fixture.path.is_dir():
            raise InventoryError('dynamic member fixture ownership differs')
        key = (source, str(fixture.path), caller.f_lineno, rule['parameter'])
        if key not in self._dynamic_keys:
            # 所有fixtureが生存中に独立verifierで期待memberを固定する。
            from git_object_sdk import msrv_git_verify as verifier
            members = verifier.revalidate_alias_and_source_map(fixture.frame, fixture.metadata, fixture.lock)
            if any(not Path(path).is_relative_to(fixture.path) for path in members):
                raise InventoryError('dynamic member outside owned fixture')
            group = dict(source_id=source, parameter=rule['parameter'], function=rule['function'],
                caller_line=caller.f_lineno, fixture=str(fixture.path), scratch=str(scratch),
                source_sha256=binding['source_sha256'], context_sha256=rule['context_sha256'],
                caller_context_sha256=binding['caller_context_sha256'], outer=rule['outer'], members=members)
            self._dynamic_keys[key] = len(self.dynamic_groups)
            self.dynamic_groups.append(group)
        event['dynamic_group'] = self._dynamic_keys[key]


def normal_parameters(value):
    if isinstance(value, Path):
        return {'$path': str(value)}
    if isinstance(value, (list, tuple)):
        return [normal_parameters(item) for item in value]
    if isinstance(value, dict):
        return {str(key): normal_parameters(item) for key, item in value.items()}
    return _jsonable(value)


def run_owned_suite(suite):
    # 入れ子のunit実行が、外側moduleの所有fixtureを早期解放しないよう分離する。
    outer = unittest.case._module_cleanups
    unittest.case._module_cleanups = []
    try:
        return unittest.TextTestRunner(verbosity=2, resultclass=PairResult).run(suite)
    finally:
        pending = unittest.case._module_cleanups
        unittest.case._module_cleanups = outer
        while pending:
            function, args, kwargs = pending.pop()
            function(*args, **kwargs)


def verify_dynamic_members(source, binding, events, groups):
    selected = [(index, group) for index, group in enumerate(groups) if group['source_id'] == source]
    for rule in binding['dynamic']:
        matching = [(index, group) for index, group in selected if group['parameter'] == rule['parameter']]
        if len(matching) != rule['calls']:
            raise InventoryError('dynamic member invocation count differs')
        for index, group in matching:
            if any(group[key] != expected for key, expected in (
                    ('function', rule['function']), ('source_sha256', binding['source_sha256']),
                    ('context_sha256', rule['context_sha256']), ('caller_context_sha256', binding['caller_context_sha256']),
                    ('outer', rule['outer']))):
                raise InventoryError('dynamic member typed context differs')
            fixture = Path(group['fixture'])
            if fixture.parent != Path(group['scratch']) or not group['members'] or any(
                    not Path(path).is_relative_to(fixture) or not isinstance(sha, str) or len(sha) != 64
                    for path, sha in group['members'].items()):
                raise InventoryError('dynamic member typed ownership differs')
            observed = [packed(event['parameters']).decode() for event in events if event.get('dynamic_group') == index]
            expected = [packed({**rule['outer'], rule['parameter']: path}).decode() for path in group['members']]
            if sorted(observed) != sorted(expected):
                raise InventoryError('dynamic member payload/count differs')
    if any(group['parameter'] not in {rule['parameter'] for rule in binding['dynamic']} for _, group in selected):
        raise InventoryError('unknown dynamic member group')


def subtest_evidence(plan, events, groups=()):
    root = Path(__file__).resolve().parents[3]
    bindings = read_json(root / SUBTEST_BINDINGS)
    for event in events:
        if 'dynamic_group' in event:
            index = event['dynamic_group']
            if (type(index) is not int or not 0 <= index < len(groups) or
                    groups[index]['source_id'] != plan['runtime_to_source'][event['id']]):
                raise InventoryError('unknown/foreign dynamic member event')
    if any(group['source_id'] not in plan['selected'] for group in groups):
        raise InventoryError('unknown dynamic member source')
    pending = []
    for source in plan['selected']:
        source_events = [event for event in events if plan['runtime_to_source'][event['id']] == source]
        observed = sorted(packed(event['parameters']).decode() for event in source_events if 'dynamic_group' not in event)
        obligations = plan.get('subtest_obligations', {}).get(source, [])
        binding = bindings['sources'].get(source)
        if binding is not None:
            if (binding['source_sha256'] != digest((root / source.split('::')[0]).read_bytes()) or
                    binding['obligations'] != obligations):
                raise InventoryError('normal reviewed subTest binding differs: ' + source)
            expected = binding['vectors']
            if binding.get('dynamic'):
                verify_dynamic_members(source, binding, source_events, groups)
        elif any(item['resolution'] == 'explicit' for item in obligations):
            # explicitは人間向けラベルも含むため、JSON payloadや実行成功へ読み替えない。
            pending.append(dict(source_id=source, obligations=obligations, observed_vectors=observed))
            continue
        else:
            expected = plan['subtest_cases'][source]
        if observed != sorted(expected):
            raise InventoryError('normal subTest payload/count differs: ' + source)
    return pending


def run_selected(plan, suite, output, *, kind='resolver-normal-unit-only'):
    result = run_owned_suite(suite)
    completed = [[plan['runtime_to_source'][name], plan['host_os']] for name in result.completed]
    record = {key: plan[key] for key in ('host_os', 'required_pairs', 'selected', 'not_required')}
    record.update(kind=kind, completed_pairs=completed,
                  started=result.started_ids, subtests=result.subtests, dynamic_groups=result.dynamic_groups, tests_run=result.testsRun,
                  failures=[dict(id=test.id(), traceback=trace) for test, trace in result.failures],
                  errors=[dict(id=test.id(), traceback=trace) for test, trace in result.errors],
                  success=result.wasSuccessful(), skips=len(result.skipped), native=False, e2e=False)
    Path(output).write_bytes(packed(record))
    try:
        pending = subtest_evidence(plan, result.subtests, result.dynamic_groups)
    except InventoryError as error:
        record.update(subtest_binding_complete=False, subtest_binding_error=str(error))
        Path(output).write_bytes(packed(record))
        raise
    record.update(pending_subtest_obligations=pending, subtest_binding_complete=not pending)
    Path(output).write_bytes(packed(record))
    verify_completed(plan, completed)
    if pending:
        raise InventoryError('normal explicit subTest binding pending; runtime result is not obligation acceptance')
    if not result.wasSuccessful() or result.skipped or result.testsRun != len(plan['selected']):
        raise InventoryError('resolver selected unit failure/skip/count mismatch')
    return record


def discover(root, pattern):
    loader = unittest.TestLoader()
    suite = loader.discover(str(root / 'scripts/testing'), pattern=pattern,
                           top_level_dir=str(root / 'scripts/testing'))
    if loader.errors:
        raise InventoryError('normal discovery import failure: ' + repr(loader.errors))
    return suite


def resolver_child(root, output, system):
    # 子も全IDを再結合する。foreign caseのsetUpClass/setUp/bodyは実行しない。
    inventory = build_inventory(root)
    policy = read_json(root / POLICY)
    suite = discover(root, 'test_resolver_*.py')
    domain_inventory = dict(inventory, rows=[row for row in inventory['rows'] if is_resolver(row['source_id'])])
    domain_policy = dict(policy, sources={source: value for source, value in policy['sources'].items()
                                        if is_resolver(source)})
    plan = dispatch(domain_inventory, domain_policy, suite, root, system)
    return run_selected(plan, plan['new_suite'], output)


def launch_resolver(root, directory, system):
    return launch_bounded(root, directory, system, 'runner_platform.normal_unit',
                          '--resolver-child', 'resolver-result.json')


def launch_bounded(root, directory, system, module, flag, result_name):
    command = [sys.executable, '-B', '-m', module, flag, str(directory)]
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE='1',
               PYTHONPATH=str(root / 'scripts/testing'), TMPDIR=str(directory))
    if system in {'linux', 'macos'}:
        raw = (root / CAPTURE).read_bytes()
        if digest(raw) != CAPTURE_SHA:
            raise InventoryError('finite capture byte identity differs')
        capture = directory / 'capture.py'
        capture.write_bytes(raw)
        command = [sys.executable, '-B', str(capture), 'resolver', str(root), *command[1:]]
        code = subprocess.run(command, cwd=root, env=env, check=False).returncode
    elif system == 'windows':
        # WindowsでPOSIX resource/nice/session設定をimport・実行しない。
        with (directory / 'stdout.raw').open('xb') as stdout, (directory / 'stderr.raw').open('xb') as stderr:
            process = subprocess.Popen(command, cwd=root, env=env, stdout=stdout, stderr=stderr)
            try:
                code = process.wait(timeout=180)
            except subprocess.TimeoutExpired:
                try:
                    process.kill()
                finally:
                    process.wait()
                code = 124
    else:
        raise InventoryError('unsupported resolver child OS')
    if code != 0:
        raise InventoryError(f'resolver child failed: {code}')
    record = read_json(directory / result_name)
    return record


def old_suite_summary(result: unittest.TestResult):
    return dict(kind='normal-unit-old-suite-result', tests_run=result.testsRun,
                failures=len(result.failures), errors=len(result.errors), skips=len(result.skipped),
                expected_failures=len(result.expectedFailures),
                unexpected_successes=len(result.unexpectedSuccesses), success=result.wasSuccessful())


def main():
    root = Path(__file__).resolve().parents[3]
    system = host_os()
    if len(sys.argv) == 3 and sys.argv[1] == '--resolver-child':
        directory = Path(sys.argv[2]).resolve(strict=True)
        if not directory.is_relative_to(root / 'tmp/acceptance'):
            raise InventoryError('resolver child output outside ignored acceptance root')
        before = admission(root)
        resolver_child(root, directory / 'resolver-result.json', system)
        if admission(root) != before:
            raise InventoryError('resolver child source drift')
        return 0
    if len(sys.argv) != 1:
        raise InventoryError('unknown normal unit arguments')
    before = admission(root)
    inventory = build_inventory(root)
    policy = read_json(root / POLICY)
    suite = discover(root, 'test_*.py')
    from . import relevant_git_unit as relevant
    from . import storybook_cleanup_unit as cleanup
    from . import tracked_link_unit as tracked
    from . import windows_ntfs_unit as windows_ntfs
    tracked_plan, remaining_inventory, remaining_policy, remainder = tracked.split(
        inventory, policy, suite, root, system)
    relevant_plan, remaining_inventory, remaining_policy, remainder = relevant.split(
        remaining_inventory, remaining_policy, remainder, root, system)
    builder_plan, remaining_inventory, remaining_policy, remainder = relevant._split_builder(
        remaining_inventory, remaining_policy, remainder, root, system)
    cleanup_plan, remaining_inventory, remaining_policy, remainder = cleanup.split(
        remaining_inventory, remaining_policy, remainder, root, system)
    windows_ntfs_plan, remaining_inventory, remaining_policy, remainder = windows_ntfs.split(
        remaining_inventory, remaining_policy, remainder, root, system)
    plan = dispatch(remaining_inventory, remaining_policy, remainder, root, system)
    # 旧テストにpolicy filterを掛けない。旧main-only/native入口にも触れない。
    result = unittest.TextTestRunner(verbosity=2).run(plan['old_suite'])
    print(packed(old_suite_summary(result)).decode(), flush=True)
    directory = Path(tempfile.mkdtemp(prefix='resolver-normal-ci-', dir=root / 'tmp/acceptance'))
    cleanup.run_domain(cleanup_plan, directory / 'storybook-cleanup-result.json', system)
    windows_ntfs.run_domain(root, directory, system, windows_ntfs_plan)
    run_selected(builder_plan, builder_plan['new_suite'], directory / 'builder-result.json',
                 kind='resolver-frame-builder-unit-only')
    record = launch_resolver(root, directory, system)
    if any(record.get(key) != plan[key] for key in ('host_os', 'required_pairs', 'selected', 'not_required')):
        raise InventoryError('resolver child/parent plan differs')
    verify_completed(plan, record['completed_pairs'])
    if record.get('success') is not True or record.get('skips') != 0 or record.get('tests_run') != len(plan['selected']):
        raise InventoryError('resolver child result differs')
    relevant_directory = Path(tempfile.mkdtemp(prefix='relevant-git-normal-ci-', dir=root / 'tmp/acceptance'))
    relevant_record = relevant.launch(root, relevant_directory, system)
    relevant.verify_record(relevant_plan, relevant_record)
    tracked_directory = Path(tempfile.mkdtemp(prefix='tracked-link-normal-ci-', dir=root / 'tmp/acceptance'))
    tracked.run_domain(root, tracked_directory, system, tracked_plan)
    if 'sdk_alias' in relevant_plan:
        alias_directory = Path(tempfile.mkdtemp(prefix='sdk-alias-normal-ci-', dir=root / 'tmp/acceptance'))
        alias_record = relevant.launch_sdk_alias(root, alias_directory, system)
        relevant.verify_sdk_alias_record(relevant_plan['sdk_alias'], alias_record)
    (directory / 'normal-plan.json').write_bytes(packed({key: value for key, value in plan.items()
        if key not in {'old_suite', 'new_suite', 'runtime_to_source'}}))
    if admission(root) != before:
        raise InventoryError('normal unit source drift')
    return 0 if result.wasSuccessful() else 1


if __name__ == '__main__':
    raise SystemExit(main())
