"""Normal-unit execution receipts and subtest evidence verification."""

import ast
import inspect
from pathlib import Path
import unittest

from .common import InventoryError, digest, packed, read_json
from .definition_paths import source_id
from .normal_binding_sources import verify_sources
from .subtests import _jsonable

SUBTEST_BINDINGS = 'scripts/testing/runner_platform/resources/normal-subtest-bindings.json'


def verify_completed(plan, completed):
    expected = [[source, plan['host_os']] for source in plan['selected']]
    if sorted(completed) != sorted(expected) or len({tuple(pair) for pair in completed}) != len(completed):
        raise InventoryError('incomplete/duplicate/unknown resolver completed pair')


class PairResult(unittest.TextTestResult):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        self.completed, self.started_ids, self.subtests = [], [], []
        self.dynamic_groups, self._dynamic_keys = [], {}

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
        source = source_id(file.relative_to(root).as_posix(), type(test).__name__ + '.' + test._testMethodName)
        binding = read_json(root / SUBTEST_BINDINGS)['sources'].get(source, {})
        rule = next((item for item in binding.get('dynamic', []) if item['parameter'] in subtest.params), None)
        if rule is None:
            return
        verify_sources(root, source, binding)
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
        contexts = {n.name: digest(ast.dump(n, include_attributes=False).encode())
                    for n in owner.body if isinstance(n, ast.FunctionDef)}
        if contexts[rule['function']] != rule['context_sha256'] or contexts[test._testMethodName] != binding['caller_context_sha256']:
            raise InventoryError('dynamic member context differs')
        fixture = frame.f_locals['f']
        scratch = frame.f_globals['RUN'] / 'scratch'
        if fixture.path.parent != scratch or fixture.path.is_symlink() or not fixture.path.is_dir():
            raise InventoryError('dynamic member fixture ownership differs')
        key = (source, str(fixture.path), caller.f_lineno, rule['parameter'])
        if key not in self._dynamic_keys:
            from git_object_sdk import msrv_git_verify as verifier
            members = verifier.revalidate_alias_and_source_map(fixture.frame, fixture.metadata, fixture.lock)
            if any(not Path(path).is_relative_to(fixture.path) for path in members):
                raise InventoryError('dynamic member outside owned fixture')
            self._dynamic_keys[key] = len(self.dynamic_groups)
            self.dynamic_groups.append(dict(source_id=source, parameter=rule['parameter'], function=rule['function'],
                caller_line=caller.f_lineno, fixture=str(fixture.path), scratch=str(scratch),
                source_sha256=binding['source_sha256'], context_sha256=rule['context_sha256'],
                caller_context_sha256=binding['caller_context_sha256'], outer=rule['outer'], members=members))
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
            for key, expected in (('function', rule['function']), ('source_sha256', binding['source_sha256']),
                                  ('context_sha256', rule['context_sha256']),
                                  ('caller_context_sha256', binding['caller_context_sha256']), ('outer', rule['outer'])):
                if group[key] != expected:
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
            verify_sources(root, source, binding)
            if binding['obligations'] != obligations:
                raise InventoryError('normal reviewed subTest binding differs: ' + source)
            expected = binding['vectors']
            if binding.get('dynamic'):
                verify_dynamic_members(source, binding, source_events, groups)
        elif any(item['resolution'] == 'explicit' for item in obligations):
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
    record.update(kind=kind, completed_pairs=completed, started=result.started_ids, subtests=result.subtests,
                  dynamic_groups=result.dynamic_groups, tests_run=result.testsRun,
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


def old_suite_summary(result):
    return dict(kind='normal-unit-old-suite-result', tests_run=result.testsRun, failures=len(result.failures),
                errors=len(result.errors), skips=len(result.skipped), expected_failures=len(result.expectedFailures),
                unexpected_successes=len(result.unexpectedSuccesses), success=result.wasSuccessful())
