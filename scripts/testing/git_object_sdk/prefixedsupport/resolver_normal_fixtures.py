"""Passive unit fixtures; no watcher, signal, Cargo, network, or E2E runner."""

import ast
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import types
from unittest.mock import patch

from . import normal_entry_fixtures as normal


def lock(packages):
    lines = ['version = 4']
    for package in packages:
        lines.append('[[package]]')
        for key, value in package.items():
            lines.append(key + ' = ' + json.dumps(value))
    return ('\n'.join(lines) + '\n').encode()


def packages(guard, after=False):
    return [dict(name=name, version=row[1 if after else 0], source=guard.REGISTRY_SOURCE,
                 checksum=row[2] if after else 'a' * 64)
            for name, row in guard.KNOWN.items()]


def prohibited(*_args, **_kwargs):
    raise AssertionError('unit fixture forbids real subprocess/native/network/signal')


class ResolverFixture:
    def __init__(self, module_file):
        source = Path(module_file).absolute()
        self.sdk = source.parent
        if source.resolve(strict=True) != source or self.sdk != Path(__file__).resolve().parents[1]:
            raise ValueError('resolver fixture must load its installed SDK source root')
        self.data = self.sdk / 'prefixedsupport/resources/resolver-normal'
        self.pins = json.loads((self.data / 'pins.json').read_bytes())
        self.baseline = json.loads(normal.authenticated_bytes(
            self.data / 'baseline.json', self.pins['baseline_sha256']))
        self.saved = {name: value for name, value in sys.modules.items()
                      if name == 'candidate_unit_package' or name.startswith('candidate_unit_package.')}
        self.run = Path(tempfile.mkdtemp(prefix='resolver-normal-unit-'))
        self.post = self.run / 'postimages/scripts/testing/git_object_sdk'
        self.post.mkdir(parents=True)
        for relative in self.pins['postimages']:
            source = self.sdk / relative
            if relative == 'prefixedsupport/normal_entry_fixtures.py':
                source = self.sdk / 'prefixedsupport/resources/normal-entry-v7/normal_entry_fixtures.py.data'
            raw = normal.authenticated_bytes(source, self.pins['installed'][relative])
            target = self.post / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(raw)
        (self.run / 'raw').mkdir()
        capture = normal.authenticated_bytes(self.data / 'host-capture.data', self.pins['capture_sha256'])
        (self.run / 'raw/capture.py').write_bytes(capture)
        self.guard = self.module('resolver_normal_guard', self.sdk / 'controller/resolver_guard.py')
        self.measure = self.module('resolver_normal_measure', self.sdk / 'controller/measure.py')
        package = types.ModuleType('candidate_unit_package')
        package.__path__ = [str(self.sdk)]
        sys.modules[package.__name__] = package
        self.files = self.module('candidate_unit_package.msrv_files', self.sdk / 'msrv_files.py')
        self.adapter = self.module('candidate_unit_package.msrv_adapter', self.sdk / 'msrv_adapter.py')
        self.io = self.module('resolver_normal_io', self.sdk / 'msrv_capture_io.py')
        self.guard.ROOT = self.run / 'synthetic-repo'
        self.guard.OUT = self.run / 'synthetic-output'
        self.guard.FRAME = self.guard.OUT / 'frame'
        self.guard.ENGINE = self.sdk
        self.guard.HOME = self.run / 'synthetic-home'
        self.guard.REGISTRY = self.guard.HOME / '.cargo/registry'
        self.guard.TOOLCHAIN = self.guard.HOME / 'toolchain'
        self.guard.PYTHON = self.guard.HOME / 'python'
        if tuple(self.guard.LIMITS) != tuple(self.baseline['limit_keys']):
            raise ValueError('original ordered limit input domain changed')

    def module(self, name, path):
        relative = path.relative_to(self.sdk).as_posix()
        if '.' not in name:
            loaded = normal.authenticated_guard(path, self.pins['installed'][relative])
            loaded.__name__ = name
            sys.modules[name] = loaded
        else:
            raw = normal.authenticated_bytes(path, self.pins['installed'][relative])
            loaded = types.ModuleType(name)
            loaded.__file__ = str(path)
            loaded.__package__ = name.rpartition('.')[0]
            sys.modules[name] = loaded
            # 相対importのpackageを先に設定し、認証済み同一bufferだけを実行する。
            exec(compile(raw, str(path), 'exec', dont_inherit=True), loaded.__dict__)
        return loaded

    def close(self):
        for name in list(sys.modules):
            if name == 'candidate_unit_package' or name.startswith('candidate_unit_package.'):
                del sys.modules[name]
        sys.modules.update(self.saved)

    def bridge(self, case, argv, env, cwd, destination, checkpoint):
        def boundary(phase):
            if phase == 'after-reap' and argv == self.guard.fixed_commands()['update']:
                self.guard._capture_scope = case.scope
                self.guard.update_wait_boundary(case.exit_for_update)
            return checkpoint(phase)
        return case.unit_process_data(argv, env, cwd, destination, boundary)

    def configure_case(self, case):
        if case._testMethodName != 'test_D1_failure_write_does_not_reopen_budget':
            return

        def observed_exit(code):
            case.assertEqual(code, 1)
            raise TimeoutError('unit observed immediate exit after alarm')

        # 旧test本体とruntime定義を変えず、即時終了要求だけをunit境界で観測する。
        boundary = patch.object(self.guard.os, '_exit', side_effect=observed_exit)
        exit_call = boundary.start()
        case.addCleanup(boundary.stop)
        case.addCleanup(exit_call.assert_called_once_with, 1)
