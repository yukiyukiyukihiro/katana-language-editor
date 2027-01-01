"""Routing unit fixture; real NTFS source joining, substituted child execution."""

import contextlib
import copy
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

from runner_platform import normal_unit as normal
from runner_platform import relevant_git_unit as relevant
from runner_platform import storybook_cleanup_unit as cleanup
from runner_platform import tracked_link_unit as tracked
from runner_platform import windows_ntfs_unit as ntfs
from runner_platform.common import digest, packed


def ntfs_inputs(test, root):
    from test_kle_host_workflow_fs import WorkspaceFilesystemTests

    inventory, policy = copy.deepcopy((test.inventory, test.policy))
    case = WorkspaceFilesystemTests(ntfs.METHOD)
    suite = unittest.TestSuite([case])
    observed, = normal.candidates(suite, root)
    test.assertEqual(observed['definition_file'], ntfs.FILE)
    test.assertEqual(observed['definition_qualname'], ntfs.SOURCE_ID.split('::')[1])
    test.assertEqual(observed['definition_hash'], ntfs.METHOD_AST_SHA256)
    test.assertEqual(digest((root / ntfs.FILE).read_bytes()), ntfs.SOURCE_SHA256)
    test.assertNotIn(ntfs.SOURCE_ID, policy['sources'])
    inventory['rows'].append(dict(source_id=ntfs.SOURCE_ID,
        definition_hash=observed['definition_hash'], collection_mode='discover',
        runtime_aliases=[], subtest_obligations=[]))
    policy['sources'][ntfs.SOURCE_ID] = copy.deepcopy(ntfs.ASSIGNMENT)
    inventory['source_manifest'].append(dict(path=ntfs.FILE, sha256=ntfs.SOURCE_SHA256))
    inventory['source_manifest'].sort(key=lambda entry: entry['path'])
    inventory['source_digest'] = digest(packed(inventory['source_manifest']))
    return inventory, policy, suite


def ordinary_plan(system):
    return dict(host_os=system, required_pairs=[], selected=[], not_required=[],
        new_suite=unittest.TestSuite(), old_suite=unittest.TestSuite(),
        runtime_to_source={}, subtest_cases={})


def ordinary_record(system):
    return dict(host_os=system, required_pairs=[], selected=[], not_required=[],
        completed_pairs=[], success=True, skips=0, tests_run=0)


def ntfs_record(system):
    selected = [ntfs.SOURCE_ID] if system == 'windows' else []
    return dict(host_os=system, required_pairs=[[ntfs.SOURCE_ID, 'windows']],
        selected=selected, not_required=[] if selected else [ntfs.SOURCE_ID],
        kind='windows-ntfs-domain-only' if selected else 'windows-ntfs-not-required',
        completed_pairs=[[source, system] for source in selected],
        started=['test_kle_host_workflow_fs.' + ntfs.SOURCE_ID.split('::')[1]] if selected else [],
        success=True, skips=0, tests_run=len(selected), failures=[], errors=[], subtests=[],
        dynamic_groups=[], pending_subtest_obligations=[], subtest_binding_complete=True,
        native=False, e2e=False)


def initial_boundaries(stack, inputs, directory, system, plan, new, record):
    inventory, policy, suite = inputs
    for target, name, value in (
        (normal, 'admission', []), (normal, 'host_os', system),
        (normal, 'build_inventory', inventory), (normal, 'read_json', policy),
        (normal, 'discover', suite),
        (tracked, 'split', (new, inventory, policy, suite)),
        (relevant, 'split', (plan, inventory, policy, suite)),
        (relevant, '_split_builder', (plan, inventory, policy, suite)),
        (cleanup, 'split', (plan, inventory, policy, suite)),
        (cleanup, 'run_domain', record), (normal, 'launch_resolver', record),
        (relevant, 'launch', record), (normal.tempfile, 'mkdtemp', directory),
    ):
        stack.enter_context(patch.object(target, name, return_value=value))


def dispatch_boundary(test, root, system, inputs, plan):
    inventory, policy, _suite = inputs

    def dispatch(actual_inventory, actual_policy, remainder, actual_root, actual_system):
        test.assertEqual((actual_root, actual_system), (root, system))
        test.assertEqual(actual_inventory['rows'], inventory['rows'][:-1])
        test.assertNotIn(ntfs.SOURCE_ID, actual_policy['sources'])
        test.assertEqual(actual_policy['sources'], {
            source: entry for source, entry in policy['sources'].items() if source != ntfs.SOURCE_ID})
        test.assertEqual(list(normal.flatten(remainder)), [])
        return plan

    return dispatch


def selected_boundary(test, root, directory, system, ordinary):
    def run_selected(plan, suite, output, *, kind):
        if kind == 'windows-ntfs-not-required':
            test.assertNotEqual(system, 'windows')
            test.assertEqual(plan['selected'], [])
            test.assertEqual(plan['not_required'], [ntfs.SOURCE_ID])
            test.assertEqual(list(normal.flatten(suite)), [])
            test.assertEqual(output, Path(directory) / 'windows-ntfs-result.json')
            return ntfs_record(system)
        test.assertEqual(kind, 'resolver-frame-builder-unit-only')
        return ordinary

    return run_selected


@contextlib.contextmanager
def routing_context(test, root, system):
    inputs = ntfs_inputs(test, root)
    plan, record = ordinary_plan(system), ordinary_record(system)
    new = dict(plan, sealed_marker='new domain plan')
    with tempfile.TemporaryDirectory() as directory, contextlib.ExitStack() as stack:
        initial_boundaries(stack, inputs, directory, system, plan, new, record)
        stack.enter_context(patch.object(sys, 'argv', ['normal-unit']))
        stack.enter_context(patch.object(normal, 'dispatch', side_effect=
            dispatch_boundary(test, root, system, inputs, plan)))
        selected = stack.enter_context(patch.object(normal, 'run_selected', side_effect=
            selected_boundary(test, root, directory, system, record)))
        launch = stack.enter_context(patch.object(normal, 'launch_bounded', return_value=ntfs_record(system)))
        route = stack.enter_context(patch.object(tracked, 'run_domain', return_value=record))
        yield directory, new, route
        assert_ntfs_execution_boundary(test, root, directory, system, selected, launch)


def assert_ntfs_execution_boundary(test, root, directory, system, selected, launch):
    kinds = [entry.kwargs['kind'] for entry in selected.call_args_list]
    if system == 'windows':
        test.assertNotIn('windows-ntfs-not-required', kinds)
        launch.assert_called_once_with(root, Path(directory) / 'windows-ntfs-child', system,
            'runner_platform.windows_ntfs_unit', '--windows-ntfs-child', 'windows-ntfs-result.json')
        test.assertTrue((Path(directory) / 'windows-ntfs-child').is_dir())
    else:
        test.assertEqual(kinds.count('windows-ntfs-not-required'), 1)
        launch.assert_not_called()
