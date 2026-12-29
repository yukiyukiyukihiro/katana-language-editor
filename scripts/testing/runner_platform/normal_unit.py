"""Compatibility boundary and orchestration for the normal unit runner."""

from pathlib import Path
import os
import subprocess
import sys
import tempfile
import unittest

from .collection_admission import admission
from .collection_contract import host_os
from .common import InventoryError, packed, read_json
from .inventory import build_inventory
from . import normal_dispatch as _dispatch
from . import normal_launch as _launch
from . import normal_results as _results
from .reporter import candidates

SDK, FILES, POLICY = _dispatch.SDK, _dispatch.FILES, _dispatch.POLICY
CAPTURE, CAPTURE_SHA = _launch.CAPTURE, _launch.CAPTURE_SHA
SUBTEST_BINDINGS = _results.SUBTEST_BINDINGS
is_resolver, flatten = _dispatch.is_resolver, _dispatch.flatten
verify_completed = _results.verify_completed
run_selected = _results.run_selected
old_suite_summary = _results.old_suite_summary
PairResult = _results.PairResult
normal_parameters = _results.normal_parameters
run_owned_suite = _results.run_owned_suite
subtest_evidence = _results.subtest_evidence


def dispatch(inventory, policy, suite, root, system):
    return _dispatch.dispatch(inventory, policy, suite, root, system, candidates_fn=candidates)


def discover(root, pattern):
    return _dispatch.discover(root, pattern)


def launch_resolver(root, directory, system):
    return launch_bounded(root, directory, system, 'runner_platform.normal_unit',
                          '--resolver-child', 'resolver-result.json')


def launch_bounded(root, directory, system, module, flag, result_name):
    return _launch.launch_bounded(root, directory, system, module, flag, result_name, subprocess)


def resolver_child(root, output, system):
    return _launch.resolver_child(root, output, system, build_inventory=build_inventory, policy_path=POLICY,
                                  read_policy=read_json, discover=discover, dispatch=dispatch,
                                  run_selected=run_selected, is_resolver=is_resolver)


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
    inventory, policy = build_inventory(root), read_json(root / POLICY)
    suite = discover(root, 'test_*.py')
    from . import relevant_git_unit as relevant
    from . import storybook_cleanup_unit as cleanup
    from . import tracked_link_unit as tracked
    from . import windows_ntfs_unit as windows_ntfs
    tracked_plan, inventory, policy, suite = tracked.split(inventory, policy, suite, root, system)
    relevant_plan, inventory, policy, suite = relevant.split(inventory, policy, suite, root, system)
    builder_plan, inventory, policy, suite = relevant._split_builder(inventory, policy, suite, root, system)
    cleanup_plan, inventory, policy, suite = cleanup.split(inventory, policy, suite, root, system)
    windows_plan, inventory, policy, suite = windows_ntfs.split(inventory, policy, suite, root, system)
    plan = dispatch(inventory, policy, suite, root, system)
    result = unittest.TextTestRunner(verbosity=2).run(plan['old_suite'])
    print(packed(old_suite_summary(result)).decode(), flush=True)
    directory = Path(tempfile.mkdtemp(prefix='resolver-normal-ci-', dir=root / 'tmp/acceptance'))
    cleanup.run_domain(cleanup_plan, directory / 'storybook-cleanup-result.json', system)
    windows_ntfs.run_domain(root, directory, system, windows_plan)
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
