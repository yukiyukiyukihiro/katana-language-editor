"""隔離した読み込み、制限時間と変更前の呼び出し契約。"""

import ast
import os
import sys
import types
from unittest.mock import patch
import uuid

from . import relevant_git_scope_ast as transforms
from .relevant_git_scope_fixtures import historical_source
from .resolver_sources import BEFORE_GUARD, guard_sources


def root_old724_exact_four_git_sources_and_registry_resvg(self, G, S, BASE):
    raw = (BASE / 'prefixedsupport/resources/after.toml').read_bytes()
    self.assertEqual(G.sha(raw), G.OLD_LOCK)
    self.assertEqual(len(G.package_map(raw)), 724)
    selected = S.locked_sources(raw, G)
    self.assertEqual({r[2] for r in selected}, {'floem', 'winit', 'vger-rs', 'understory'})
    self.assertEqual(len(selected), 4)
    self.assertTrue(all(key[2] == G.REGISTRY_SOURCE for key in G.package_map(raw) if key[0] in ('resvg', 'usvg')))


def second_observation_change_is_fail_closed_unit_double(self, G, S, BASE):
    with patch.object(S, 'observe', side_effect=[{'files': {}}, {'files': {'tamper': 'b'}}]):
        with self.assertRaisesRegex(ValueError, 'changed during observation'):
            S.inventory(b'unit double', BASE, G)


def streamed_stdout_and_stderr_cap_before_allocation_unit_double(self, G, S, BASE):
    for stdout, stderr in ((b'x' * 64, b''), (b'x' * 20, b'e' * 20)):
        streams = []
        for raw in (stdout, stderr):
            read_fd, write_fd = os.pipe()
            os.write(write_fd, raw)
            os.close(write_fd)
            streams.append(os.fdopen(read_fd, 'rb', buffering=0))
        child = types.SimpleNamespace(stdin=None, stdout=streams[0], stderr=streams[1],
                                      wait=lambda timeout: 0, poll=lambda: 0)
        with patch.object(S.subprocess, 'Popen', return_value=child), patch.object(S, 'OUTPUT', 32):
            with self.assertRaisesRegex(ValueError, 'streamed output cap'):
                S.git(['unit-double'], BASE, G)
        self.assertTrue(all(stream.closed for stream in streams))


def guard_rejects_nonold_lock_before_loading_helper(self, G):
    with patch.object(G, 'read', side_effect=AssertionError('must not load')):
        with self.assertRaisesRegex(ValueError, 'authenticated old lock'):
            G.git_inventory(b'new mutable root lock')


def guard_loads_exact_pinned_library_raw_without_ambient_import(self, G, BASE):
    with patch.object(G, 'ENGINE', BASE):
        helper = G._git_scope_helper()
    self.assertEqual(helper.__file__, str(BASE / '_resolver_git_scope.py'))
    self.assertTrue(callable(helper.inventory))
    self.assertNotIn('_resolver_git_scope_retained', sys.modules)


def tampered_helper_rejected_before_compile_body_or_io_unit_double(self, G, BASE):
    target = BASE / ('must-not-exist-' + uuid.uuid4().hex)
    raw = ('open(' + repr(str(target)) + ", 'wb').write(b'BODY EXECUTED')\n").encode()
    with patch.object(G, 'read', return_value=raw), patch.object(G, 'compile',
            side_effect=AssertionError('untrusted compile'), create=True), patch.object(G, 'exec',
            side_effect=AssertionError('untrusted body'), create=True):
        with self.assertRaisesRegex(ValueError, 'unreviewed resolver Git helper bytes'):
            G._git_scope_helper()
    self.assertFalse(target.exists())


def helper_load_budget_starts_before_retained_read_unit_double(self, G, BASE):
    raw = (BASE / '_resolver_git_scope.py').read_bytes()
    with patch.object(G, 'read', return_value=raw), patch.object(G.time, 'monotonic', side_effect=[0, 2]), \
            patch.object(G, 'exec', side_effect=AssertionError('body after deadline'), create=True):
        with self.assertRaisesRegex(ValueError, 'helper load budget'):
            G._git_scope_helper()


def local_git_deadline_kills_and_reaps_only_owned_child_unit_double(self, G, S, BASE):
    streams = []
    for _number in range(2):
        read_fd, write_fd = os.pipe()
        os.close(write_fd)
        streams.append(os.fdopen(read_fd, 'rb', buffering=0))
    events = []
    child = types.SimpleNamespace(stdin=None, stdout=streams[0], stderr=streams[1],
                                  poll=lambda: None, kill=lambda: events.append('kill-owned'),
                                  wait=lambda timeout: events.append(('reap-owned', timeout)))
    with patch.object(S.subprocess, 'Popen', return_value=child), \
            patch.object(S.time, 'monotonic', side_effect=[0, 2]):
        with self.assertRaisesRegex(ValueError, 'read deadline'):
            S.git(['unit-double'], BASE, G)
    self.assertEqual(events, ['kill-owned', ('reap-owned', 1)])
    self.assertTrue(all(stream.closed for stream in streams))


def unchanged_guard_constants_functions_and_explicit_frozen_callers(self, G, BASE, DATA):
    before = ast.parse(historical_source(DATA, 'preimage/resolver_guard.py.data'))
    after = ast.parse(guard_sources(BASE / 'controller/resolver_guard.py', BEFORE_GUARD)[1])
    changed = {'git_inventory', '_git_scope_helper', 'require_cached_git', 'validate_review', 'Scope'}
    def nodes(tree):
        return [ast.dump(n, include_attributes=False) for n in tree.body
                if not isinstance(n, (ast.FunctionDef, ast.ClassDef)) or n.name not in changed]
    self.assertEqual(nodes(before), nodes(after))
    self.assertEqual(len(G.CONTROLLERS), 15)
    self.assertEqual(len(G.OLD_CONTROLLERS), 10)
    self.assertNotIn('_resolver_git_scope.py', G.CONTROLLERS)
    inventory_calls = [n for n in ast.walk(after) if isinstance(n, ast.Call)
                       and isinstance(n.func, ast.Name) and n.func.id == 'git_inventory']
    self.assertEqual(len(inventory_calls), 3)
    self.assertTrue(all(len(n.args) == 1 for n in inventory_calls))
    source = ast.unparse(after)
    self.assertIn("git_inventory(receipt(freeze['old_before']))", source)
    self.assertIn("git_inventory(receipt(review['old_before']))", source)
    original = {n.name: n for n in before.body if isinstance(n, (ast.ClassDef, ast.FunctionDef))}
    normalized = {n.name: n for n in transforms.RestoreInventoryCalls().visit(after).body
                  if isinstance(n, (ast.ClassDef, ast.FunctionDef))}
    for name in ('Scope', 'validate_review'):
        self.assertEqual(ast.dump(original[name]), ast.dump(normalized[name]))


def builder_postimage_all_signature_callers_and_no_other_edits(self, DATA):
    before = ast.parse(historical_source(DATA, 'preimage/frame_builder.py.data'))
    after = ast.parse(historical_source(DATA, 'candidate/frame_builder.py.data'))
    calls = [n for n in ast.walk(after) if isinstance(n, ast.Call)
             and isinstance(n.func, ast.Attribute) and isinstance(n.func.value, ast.Name)
             and n.func.value.id == 'g' and n.func.attr == 'git_inventory']
    self.assertEqual(len(calls), 3)
    self.assertTrue(all(len(call.args) == 1 for call in calls))
    self.assertEqual(ast.dump(before), ast.dump(transforms.RestoreCallerAPI().visit(after)))


def resource_limits_are_active(self):
    import resource
    self.assertTrue(sys.dont_write_bytecode)
    self.assertEqual(os.getpriority(os.PRIO_PROCESS, 0), 19)
    for limit, value in ((resource.RLIMIT_CPU, 180), (resource.RLIMIT_NOFILE, 256),
                         (resource.RLIMIT_FSIZE, 128 * 1024 ** 2)):
        self.assertEqual(resource.getrlimit(limit), (value, value))
