"""Bounded resolver child launch and result loading."""

import os
from pathlib import Path
import subprocess
import sys

from .common import InventoryError, digest, read_json

CAPTURE = 'scripts/testing/runner_platform/resources/resolver-capture.data'
CAPTURE_SHA = '6a0e0dd511bab48dfd8c849158b9f8499710ee70898679a2be4fd6916a37f53b'


def launch_bounded(root, directory, system, module, flag, result_name, subprocess_module=subprocess):
    command = [sys.executable, '-B', '-m', module, flag, str(directory)]
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE='1', PYTHONPATH=str(root / 'scripts/testing'), TMPDIR=str(directory))
    if system in {'linux', 'macos'}:
        raw = (root / CAPTURE).read_bytes()
        if digest(raw) != CAPTURE_SHA:
            raise InventoryError('finite capture byte identity differs')
        capture = directory / 'capture.py'
        capture.write_bytes(raw)
        command = [sys.executable, '-B', str(capture), 'resolver', str(root), *command[1:]]
        code = subprocess_module.run(command, cwd=root, env=env, check=False).returncode
    elif system == 'windows':
        with (directory / 'stdout.raw').open('xb') as stdout, (directory / 'stderr.raw').open('xb') as stderr:
            process = subprocess_module.Popen(command, cwd=root, env=env, stdout=stdout, stderr=stderr)
            try:
                code = process.wait(timeout=180)
            except subprocess_module.TimeoutExpired:
                try:
                    process.kill()
                finally:
                    process.wait()
                code = 124
    else:
        raise InventoryError('unsupported resolver child OS')
    if code != 0:
        raise InventoryError(f'resolver child failed: {code}')
    return read_json(directory / result_name)


def launch_resolver(root, directory, system, subprocess_module=subprocess):
    return launch_bounded(root, directory, system, 'runner_platform.normal_unit',
                          '--resolver-child', 'resolver-result.json', subprocess_module)


def resolver_child(root, output, system, *, build_inventory, policy_path, read_policy, discover,
                   dispatch, run_selected, is_resolver):
    inventory = build_inventory(root)
    policy = read_policy(root / policy_path)
    suite = discover(root, 'test_resolver_*.py')
    domain_inventory = dict(inventory, rows=[row for row in inventory['rows'] if is_resolver(row['source_id'])])
    domain_policy = dict(policy, sources={source: value for source, value in policy['sources'].items()
                                          if is_resolver(source)})
    plan = dispatch(domain_inventory, domain_policy, suite, root, system)
    return run_selected(plan, plan['new_suite'], output)
