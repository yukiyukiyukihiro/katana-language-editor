"""Retained tiny real-Git regressions and separately labelled pure HOST units."""

import ast
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import types
import unittest
from unittest.mock import patch
import uuid
import zlib

from .prefixedsupport import relevant_git_scope_fixtures as fixtures
from .prefixedsupport import relevant_git_scope_ast as transforms

BASE = Path(__file__).resolve().parent
ROOT = BASE.parents[2]
DATA = BASE / 'prefixedsupport/resources/relevant-git-v1'


def setUpModule():
    global G, S, FIXTURES, OWN
    OWN, G, S = fixtures.open_modules(__file__)
    FIXTURES = Path(OWN.name)


def tearDownModule():
    OWN.cleanup()


def lock(sources, registry=True):
    packages = [dict(name='tiny-' + str(i), version='1.0.0', source=source)
                for i, source in enumerate(sources)]
    if registry:
        packages.append(dict(name='resvg', version='0.47.0', source=G.REGISTRY_SOURCE, checksum='a' * 64))
    return ('version = 4\n' + ''.join('[[package]]\n' + ''.join(
        name + ' = ' + json.dumps(value) + '\n' for name, value in package.items())
        for package in packages)).encode()


class RealGitFixtures(unittest.TestCase):
    """Actual /usr/bin/git; mutations confined to retained tiny own fixtures."""

    def setUp(self):
        self.root = FIXTURES / (self._testMethodName + '-' + uuid.uuid4().hex)
        self.cache = self.root / 'cache'
        (self.cache / 'checkouts').mkdir(parents=True)
        (self.cache / 'db').mkdir()
        self.row = self.repository('floem', 'lapce')
        self.raw = lock([self.row['source']])

    def run_git(self, cwd, *args):
        result = subprocess.run(['/usr/bin/git', '-c', 'core.hooksPath=/dev/null', *args],
                                cwd=cwd, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                stderr=subprocess.PIPE, timeout=3, check=False,
                                env={**S.ENV, 'GIT_ALLOW_PROTOCOL': 'file', 'GIT_CONFIG_COUNT': '0',
                                     'GIT_AUTHOR_NAME': 'Fixture', 'GIT_AUTHOR_EMAIL': 'fixture@example.invalid',
                                     'GIT_COMMITTER_NAME': 'Fixture', 'GIT_COMMITTER_EMAIL': 'fixture@example.invalid',
                                     'GIT_AUTHOR_DATE': '2020-01-01T00:00:00+0000',
                                     'GIT_COMMITTER_DATE': '2020-01-01T00:00:00+0000'})
        self.assertEqual(result.returncode, 0, result.stderr.decode(errors='replace'))
        return result.stdout

    def repository(self, name, owner):
        origin = self.root / ('origin-' + name)
        origin.mkdir()
        self.run_git(origin, 'init', '-q', '--template=', '-b', 'master')
        (origin / 'Cargo.toml').write_bytes(b'[package]\nname="tiny"\nversion="1.0.0"\n')
        (origin / 'src').mkdir()
        (origin / 'src/lib.rs').write_bytes(b'pub fn fixture() {}\n')
        self.run_git(origin, 'add', '.')
        self.run_git(origin, 'commit', '-q', '-m', 'tiny fixture')
        revision = self.run_git(origin, 'rev-parse', 'HEAD').decode().strip()
        group = name + '-' + hashlib.sha256((owner + '/' + name).encode()).hexdigest()[:16]
        database = self.cache / 'db' / group
        self.run_git(self.root, 'clone', '-q', '--bare', '--no-hardlinks', str(origin), str(database))
        # Cargo db carries no upstream remote identity; lock full commit is the trust root.
        self.run_git(self.root, '--git-dir=' + str(database), 'config', '--remove-section', 'remote.origin')
        parent = self.cache / 'checkouts' / group
        parent.mkdir()
        checkout = parent / revision[:7]
        self.run_git(self.root, 'clone', '-q', '--no-hardlinks', str(database), str(checkout))
        self.run_git(checkout, 'config', 'remote.origin.url', database.as_uri())
        source = 'git+https://github.com/' + owner + '/' + name + '?rev=' + revision[:12] + '#' + revision
        return dict(checkout=checkout, database=database, admin=checkout / '.git',
                    group=group, commit=revision, source=source)

    def inventory(self, raw=None):
        return S.inventory(self.raw if raw is None else raw, self.cache, G)

    def reject(self, pattern=None):
        with self.assertRaises((ValueError, OSError, subprocess.SubprocessError)) as caught:
            self.inventory()
        if pattern:
            self.assertRegex(str(caught.exception), pattern)

    def test_all_four_identities_and_registry_resvg_not_selected(self):
        rows = [self.row, self.repository('winit', 'lapce'), self.repository('vger-rs', 'lapce'),
                self.repository('understory', 'jrmoulton')]
        result = self.inventory(lock([r['source'] for r in rows] + [self.row['source']]))
        self.assertEqual([r['source'] for r in result['sources']], sorted(r['source'] for r in rows))
        self.assertEqual({r['commit'] for r in result['sources']}, {r['commit'] for r in rows})
        self.assertFalse(any('resvg' in str(Path(p).relative_to(self.cache)) for p in result['files']))
        self.assertEqual(result['old_lock_sha256'], G.sha(lock([r['source'] for r in rows] + [self.row['source']])))

    def test_unrelated_source_and_directory_symlinks_never_opened(self):
        unrelated = self.cache / 'checkouts/resvg-0123456789abcdef/1234567'
        unrelated.mkdir(parents=True)
        (unrelated / 'README.md').symlink_to('../../README.md')
        (unrelated / 'linked-directory').symlink_to(self.row['checkout'], target_is_directory=True)
        (self.cache / 'checkouts/foreign-0123456789abcdef').symlink_to(unrelated, target_is_directory=True)
        events = []
        def seen(event, args):
            if event in ('open', 'os.scandir') and isinstance(args[0], (str, bytes, os.PathLike)):
                events.append(os.fsdecode(args[0]))
        sys.addaudithook(seen)
        self.assertEqual(len(self.inventory()['sources']), 1)
        self.assertFalse(any(str(unrelated.parent) in p for p in events))

    def test_missing_selected_commit(self):
        self.raw = lock([self.row['source'].replace(self.row['commit'], 'f' * 40).replace(self.row['commit'][:12], 'f' * 12)])
        self.reject('missing/ambiguous')

    def test_duplicate_selected_commit_rejected(self):
        shutil.copytree(self.row['checkout'], self.row['checkout'].with_name('duplicate'))
        self.reject('missing/ambiguous')

    def test_duplicate_cache_group_rejected(self):
        target = self.cache / 'checkouts/floem-0000000000000000'
        target.mkdir()
        shutil.copytree(self.row['checkout'], target / 'duplicate')
        self.reject('missing/ambiguous')

    def test_mutable_head_rejected(self):
        (self.row['checkout'] / 'src/lib.rs').write_bytes(b'pub fn changed() {}\n')
        self.run_git(self.row['checkout'], 'add', '.')
        self.run_git(self.row['checkout'], 'commit', '-q', '-m', 'unlocked fixture commit')
        self.reject('missing/ambiguous')

    def test_uncommitted_selected_source_tamper(self):
        (self.row['checkout'] / 'src/lib.rs').write_bytes(b'pub fn changed() {}\n')
        self.reject('tracked source differs')

    def test_selected_source_symlink_rejected(self):
        (self.row['checkout'] / 'README.md').symlink_to('Cargo.toml')
        self.reject('symlink')

    def test_selected_directory_symlink_rejected(self):
        (self.row['checkout'] / 'linked').symlink_to('src', target_is_directory=True)
        self.reject('symlink')

    def test_selected_checkout_symlink_rejected(self):
        checkout = self.row['checkout']
        checkout.rename(self.root / 'moved-checkout')
        checkout.symlink_to(self.root / 'moved-checkout', target_is_directory=True)
        self.reject('symlink/type')

    def test_selected_admin_symlink_rejected(self):
        admin = self.row['admin']
        admin.rename(self.root / 'moved-admin')
        admin.symlink_to(self.root / 'moved-admin', target_is_directory=True)
        self.reject('symlink')

    def test_selected_origin_identity_mismatch(self):
        self.run_git(self.row['checkout'], 'config', 'remote.origin.url', 'https://example.invalid/unrelated')
        self.reject('identity mismatch')

    def test_database_missing_selected_commit(self):
        path = self.row['database'] / 'objects' / self.row['commit'][:2] / self.row['commit'][2:]
        path.rename(path.with_name(path.name + '.retained-missing'))
        self.reject('Git read failed')

    def test_commit_object_hash_tamper(self):
        path = self.row['admin'] / 'objects' / self.row['commit'][:2] / self.row['commit'][2:]
        data = self.run_git(self.row['checkout'], 'cat-file', 'commit', self.row['commit'])
        content = b'commit ' + str(len(data)).encode() + b'\x00' + data
        path.parent.mkdir(exist_ok=True)
        if path.exists():
            path.chmod(0o600)
        path.write_bytes(zlib.compress(content.replace(b'tiny fixture', b'evil fixture')))
        self.reject('commit object identity changed')

    def test_tree_object_hash_tamper(self):
        tree = self.run_git(self.row['checkout'], 'rev-parse', 'HEAD^{tree}').decode().strip()
        path = self.row['admin'] / 'objects' / tree[:2] / tree[2:]
        data = self.run_git(self.row['checkout'], 'cat-file', 'tree', tree)
        content = b'tree ' + str(len(data)).encode() + b'\x00' + data
        path.parent.mkdir(exist_ok=True)
        if path.exists():
            path.chmod(0o600)
        path.write_bytes(zlib.compress(content.replace(b'Cargo.toml', b'CarGo.toml')))
        (self.row['checkout'] / 'Cargo.toml').rename(self.row['checkout'] / 'CarGo.toml')
        self.reject('tree/blob object identity changed|Git read failed')

    def test_database_blob_object_tamper_rejected(self):
        oid = self.run_git(self.row['checkout'], 'rev-parse', 'HEAD:src/lib.rs').decode().strip()
        path = self.row['database'] / 'objects' / oid[:2] / oid[2:]
        data = self.run_git(self.row['checkout'], 'cat-file', 'blob', oid)
        path.parent.mkdir(exist_ok=True)
        if path.exists():
            path.chmod(0o600)
        changed = data.replace(b'fixture', b'changed')
        path.write_bytes(zlib.compress(b'blob ' + str(len(changed)).encode() + b'\x00' + changed))
        self.reject('tree/blob object identity changed')

    def test_real_git_output_cap_is_streamed(self):
        previous = S.OUTPUT
        S.OUTPUT = 32
        try:
            with self.assertRaisesRegex(ValueError, 'streamed output cap'):
                S.git(['config', '--no-includes', '--file', str(self.row['admin'] / 'config'),
                       '--null', '--list'], self.cache, G)
        finally:
            S.OUTPUT = previous

    def test_other_revision_in_same_group_symlink_tree_never_opened(self):
        unrelated = self.row['checkout'].with_name('other-revision')
        self.run_git(self.root, 'clone', '-q', '--no-hardlinks', self.row['database'].as_uri(), str(unrelated))
        (unrelated / 'README.md').symlink_to('Cargo.toml')
        self.run_git(unrelated, 'add', 'README.md')
        self.run_git(unrelated, 'commit', '-q', '-m', 'other revision')
        self.assertEqual(len(self.inventory()['sources']), 1)

    def test_file_tamper_between_observations_rejected(self):
        marker = self.row['checkout'] / '.cargo-ok'
        marker.write_bytes(b'first')
        changed, calls = False, 0
        def mutate(event, args):
            nonlocal changed, calls
            if not changed and event == 'subprocess.Popen' and 'config' in args[1]:
                calls += 1
                if calls == 3:
                    # 2回目の実Git観測でのみ変え、1回目との差分を検出させる。
                    changed = True
                    marker.write_bytes(b'changed')
        sys.addaudithook(mutate)
        self.reject('changed during observation')
        self.assertTrue(changed)

    def test_config_include_and_promisor_rejected(self):
        (self.row['admin'] / 'config').write_bytes((self.row['admin'] / 'config').read_bytes()
                                                 + b'[include]\npath = /nonexistent\n')
        self.reject('config/include/promisor')

    def test_shared_object_store_is_authenticated(self):
        checkout = self.row['checkout']
        checkout.rename(self.root / 'unused-original-checkout')
        self.run_git(self.root, 'clone', '-q', '--shared', str(self.row['database']), str(checkout))
        self.run_git(checkout, 'config', 'remote.origin.url', self.row['database'].as_uri())
        result = self.inventory()
        alternates = str(checkout / '.git/objects/info/alternates')
        self.assertIn(alternates, result['files'])
        self.assertIn(str(self.row['database'] / 'objects'), result['sources'][0]['stores'])

    def test_alternate_escape_rejected(self):
        info = self.row['admin'] / 'objects/info/alternates'
        info.write_text(str(self.root / 'origin-floem/.git/objects') + '\n')
        self.reject('escapes cache')

    def test_alternate_cycle_rejected(self):
        info = self.row['database'] / 'objects/info/alternates'
        info.write_text(str(self.row['database'] / 'objects') + '\n')
        self.reject('cycle')

    def test_gitfile_and_common_admin_are_authenticated(self):
        checkout = self.row['checkout']
        self.row['admin'].rename(self.root / 'unused-original-admin')
        admin = self.row['database'] / 'worktrees/tiny-fixture'
        admin.mkdir(parents=True)
        (admin / 'HEAD').write_text(self.row['commit'] + '\n')
        (admin / 'commondir').write_text('../..\n')
        (checkout / '.git').write_text('gitdir: ' + str(admin) + '\n')
        result = self.inventory()
        self.assertIn(str(checkout / '.git'), result['files'])
        self.assertIn(str(Path(result['sources'][0]['admin']) / 'commondir'), result['files'])
        self.assertEqual(result['sources'][0]['common'], str(self.row['database']))

    def test_committed_symlink_cannot_be_substituted_with_regular_file(self):
        checkout = self.row['checkout']
        linked = checkout / 'linked'
        linked.symlink_to('Cargo.toml')
        self.run_git(checkout, 'add', 'linked')
        self.run_git(checkout, 'commit', '-q', '-m', 'selected committed symlink')
        revision = self.run_git(checkout, 'rev-parse', 'HEAD').decode().strip()
        shutil.copytree(checkout / '.git/objects', self.row['database'] / 'objects', dirs_exist_ok=True)
        self.raw = lock(['git+https://github.com/lapce/floem?rev=' + revision[:12] + '#' + revision])
        linked.rename(self.root / 'retained-symlink')
        linked.write_bytes(b'Cargo.toml')
        self.reject('selected symlink/submodule')

    def test_missing_pointer_rejected(self):
        self.row['admin'].rename(self.root / 'unused-admin')
        (self.row['checkout'] / '.git').write_text('gitdir: /nonexistent\n')
        self.reject()

    def test_missing_selected_group(self):
        self.raw = lock([self.row['source'].replace('/floem?', '/absent?')])
        self.reject('missing/ambiguous')

    def test_frozen_inventory_detects_admin_and_untracked_changes(self):
        before = self.inventory()
        (self.row['admin'] / 'description').write_bytes(b'changed admin\n')
        (self.row['checkout'] / '.cargo-ok').write_bytes(b'changed untracked\n')
        self.assertNotEqual(before, self.inventory())


class PureUnitDoubles(unittest.TestCase):
    """Pure AST/data/doubles only; not real cache/source/SDK acceptance."""

    def test_root_old724_exact_four_git_sources_and_registry_resvg(self):
        raw = (BASE / 'prefixedsupport/resources/after.toml').read_bytes()
        self.assertEqual(G.sha(raw), G.OLD_LOCK)
        self.assertEqual(len(G.package_map(raw)), 724)
        selected = S.locked_sources(raw, G)
        self.assertEqual({r[2] for r in selected}, {'floem', 'winit', 'vger-rs', 'understory'})
        self.assertEqual(len(selected), 4)
        self.assertTrue(all(key[2] == G.REGISTRY_SOURCE for key in G.package_map(raw) if key[0] in ('resvg', 'usvg')))

    def test_unsupported_or_mutable_revision_query_rejected(self):
        for source in ('git+https://example.invalid/a?branch=main#' + 'a' * 40,
                       'git+https://example.invalid/a?rev=bbbbbbb#' + 'a' * 40,
                       'git+https://example.invalid/a?rev=aaaaaaa&rev=aaaaaaa#' + 'a' * 40):
            with self.subTest(source=source), self.assertRaises(ValueError):
                S.locked_sources(lock([source]), G)

    def test_second_observation_change_is_fail_closed_unit_double(self):
        with patch.object(S, 'observe', side_effect=[{'files': {}}, {'files': {'tamper': 'b'}}]):
            with self.assertRaisesRegex(ValueError, 'changed during observation'):
                S.inventory(b'unit double', BASE, G)

    def test_streamed_stdout_and_stderr_cap_before_allocation_unit_double(self):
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

    def test_guard_rejects_nonold_lock_before_loading_helper(self):
        with patch.object(G, 'read', side_effect=AssertionError('must not load')):
            with self.assertRaisesRegex(ValueError, 'authenticated old lock'):
                G.git_inventory(b'new mutable root lock')

    def test_guard_loads_exact_pinned_library_raw_without_ambient_import(self):
        with patch.object(G, 'ENGINE', BASE):
            helper = G._git_scope_helper()
        self.assertEqual(helper.__file__, str(BASE / '_resolver_git_scope.py'))
        self.assertTrue(callable(helper.inventory))
        self.assertNotIn('_resolver_git_scope_retained', sys.modules)

    def test_tampered_helper_rejected_before_compile_body_or_io_unit_double(self):
        target = BASE / ('must-not-exist-' + uuid.uuid4().hex)
        raw = ('open(' + repr(str(target)) + ", 'wb').write(b'BODY EXECUTED')\n").encode()
        with patch.object(G, 'read', return_value=raw), patch.object(G, 'compile',
                side_effect=AssertionError('untrusted compile'), create=True), patch.object(G, 'exec',
                side_effect=AssertionError('untrusted body'), create=True):
            with self.assertRaisesRegex(ValueError, 'unreviewed resolver Git helper bytes'):
                G._git_scope_helper()
        self.assertFalse(target.exists())

    def test_helper_load_budget_starts_before_retained_read_unit_double(self):
        raw = (BASE / '_resolver_git_scope.py').read_bytes()
        with patch.object(G, 'read', return_value=raw), patch.object(G.time, 'monotonic', side_effect=[0, 2]), \
                patch.object(G, 'exec', side_effect=AssertionError('body after deadline'), create=True):
            with self.assertRaisesRegex(ValueError, 'helper load budget'):
                G._git_scope_helper()

    def test_local_git_deadline_kills_and_reaps_only_owned_child_unit_double(self):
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

    def test_unchanged_guard_constants_functions_and_explicit_frozen_callers(self):
        before = ast.parse((DATA / 'preimage/resolver_guard.py.data').read_bytes())
        after = ast.parse((BASE / 'controller/resolver_guard.py').read_bytes())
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

    def test_builder_postimage_all_signature_callers_and_no_other_edits(self):
        before = ast.parse((DATA / 'preimage/frame_builder.py.data').read_bytes())
        after = ast.parse((DATA / 'candidate/frame_builder.py.data').read_bytes())
        calls = [n for n in ast.walk(after) if isinstance(n, ast.Call)
                 and isinstance(n.func, ast.Attribute) and isinstance(n.func.value, ast.Name)
                 and n.func.value.id == 'g' and n.func.attr == 'git_inventory']
        self.assertEqual(len(calls), 3)
        self.assertTrue(all(len(call.args) == 1 for call in calls))
        self.assertEqual(ast.dump(before), ast.dump(transforms.RestoreCallerAPI().visit(after)))

    def test_resource_limits_are_active(self):
        import resource
        self.assertTrue(sys.dont_write_bytecode)
        self.assertEqual(os.getpriority(os.PRIO_PROCESS, 0), 19)
        for limit, value in ((resource.RLIMIT_CPU, 180), (resource.RLIMIT_NOFILE, 256),
                             (resource.RLIMIT_FSIZE, 128 * 1024 ** 2)):
            self.assertEqual(resource.getrlimit(limit), (value, value))


if __name__ == '__main__':
    unittest.main(verbosity=2)
