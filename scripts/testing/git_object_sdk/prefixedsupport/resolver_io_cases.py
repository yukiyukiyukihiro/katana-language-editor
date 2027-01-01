"""収集プロセスとロック変更の境界を再現する単体検査の入力。"""

import ast
import os
import sys
import types
from unittest.mock import patch

from . import resolver_normal_fixtures as fixtures


def prepare_capture(self, G, IO):
    self.role = 'update'
    self.destination = self.path / self.role
    self.destination.mkdir()
    self.events = []
    self.waits = iter([0, -15])
    self.process = types.SimpleNamespace(pid=123, wait=lambda: wait(self), kill=lambda: self.fail('Cargo SIGKILL'))
    self.guard = types.SimpleNamespace(FRAME=self.path, ROOT=self.path, OUT=self.path,
        ROLES=G.ROLES, fixed_commands=G.fixed_commands, fixed_env=G.fixed_env, require=G.require,
        update_wait_boundary=lambda code: self.events.append(('boundary', code)),
        request_capture_stop=lambda: stop(self, self.path))
    self.patches = [patch.dict(sys.modules, {'_kle_dependency_resolver_guard': self.guard}),
        patch.object(IO.subprocess, 'Popen', return_value=self.process),
        patch.object(IO.os, 'getpgid', return_value=os.getpgrp())]
    for p in self.patches:
        p.start()
        self.addCleanup(p.stop)


def wait(self):
    self.events.append('wait')
    value = next(self.waits)
    if isinstance(value, BaseException):
        raise value
    return value


def stop(self, output):
    self.assertEqual(output, self.path)
    self.events.append('owned-original-timeout-stop')
    return 0


def prepare_boundary(self, G):
    self.root, self.frame = self.path / 'repo', self.path / 'frame'
    self.root.mkdir()
    self.frame.mkdir()
    self.old = self.file('old.lock', fixtures.lock(fixtures.packages(G)))
    self.path_lock = self.root / 'Cargo.lock'
    self.path_lock.write_bytes(fixtures.lock(fixtures.packages(G, True)))
    self.scope = G.Scope.__new__(G.Scope)
    self.scope.current_role = 'update'
    self.scope.binding = dict(frame_id='unit', run_id='a' * 32, controller_sha256='b' * 64)
    self.scope.plan = dict(old_before=G.descriptor(self.old), frame_id='unit')
    for p in (patch.object(G, 'ROOT', self.root), patch.object(G, 'FRAME', self.frame),
              patch.object(G, '_capture_scope', self.scope)):
        p.start()
        self.addCleanup(p.stop)
    G.dump(self.frame / 'lock-window-open.json', dict(role='update', frame_id='unit', run_id='a' * 32))


def assert_watcher_contract(self, POST):
    source = (POST / 'controller/resolver_run.sh').read_text()
    loop = source[source.index('  while kill -0'):]
    self.assertLess(loop.index('resolver-capture-stop-request.json'), loop.index('owned-completion.json'))
    self.assertIn('stop-owned --frame "$frame" --repo "$root"', loop)
    self.assertIn('wait "$stage_pid"', loop)
    self.assertIn('--kill-after=10s', source)
    tree = ast.parse((POST / 'msrv_capture_io.py').read_bytes())
    private = next(n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == '_capture_resolver_process')
    calls = [n.func.attr for n in ast.walk(private) if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute)]
    self.assertFalse({'kill', 'killpg', 'terminate', 'stop'} & set(calls))


def assert_capture_ast(self, POST):
    def functions(path):
        return {n.name: ast.dump(n, include_attributes=False) for n in ast.parse(path.read_bytes()).body
                if isinstance(n, ast.FunctionDef)}
    old, new = self.fixture.baseline['io_functions'], functions(POST / 'msrv_capture_io.py')
    self.assertTrue(all(new[name] == value for name, value in old.items()))


def reject_after_reap_swap(self, G, IO):
    directory = self.frame / 'update'
    directory.mkdir()
    process = types.SimpleNamespace(pid=123, wait=lambda: 0,
                                    kill=lambda: self.fail('Cargo SIGKILL'))
    def checkpoint(phase):
        if phase == 'after-reap':
            self.file('replacement', self.path_lock.read_bytes()).replace(self.path_lock)
        self.scope.verify_lock_for_current_role()
    with (patch.dict(sys.modules, {'_kle_dependency_resolver_guard': G}),
          patch.object(IO.subprocess, 'Popen', return_value=process),
          patch.object(IO.os, 'getpgid', return_value=os.getpgrp()),
          patch.object(G, 'OUT', self.path), self.assertRaises(ValueError)):
        IO._capture_resolver_process('update', checkpoint)
    self.assertTrue((self.frame / 'update-wait-boundary.json').is_file())
    self.assertTrue((self.path / 'resolver-capture-stop-request.json').is_file())
    self.assertFalse((self.frame / 'updated-lock.json').exists())
