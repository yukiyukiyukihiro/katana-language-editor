"""Actual tiny Git fixtures; no shared cache or mocked Git/filesystem results."""

import hashlib
import os
from pathlib import Path
import shutil
import sys
import unittest

from . import test_relevant_git_scope as old

def setUpModule():
    global G, S
    old.setUpModule()
    G, S = old.G, old.S


def tearDownModule():
    old.tearDownModule()


class TrackedLinkFixtures(unittest.TestCase):
    setUp = old.RealGitFixtures.setUp
    run_git = old.RealGitFixtures.run_git
    repository = old.RealGitFixtures.repository
    inventory = old.RealGitFixtures.inventory
    reject = old.RealGitFixtures.reject

    def commit_links(self, links):
        checkout = self.row['checkout']
        for name, target in links.items():
            path = checkout / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.symlink_to(target)
        self.run_git(checkout, 'add', '.')
        self.run_git(checkout, 'commit', '-q', '-m', 'authenticated aliases')
        revision = self.run_git(checkout, 'rev-parse', 'HEAD').decode().strip()
        shutil.copytree(checkout / '.git/objects', self.row['database'] / 'objects', dirs_exist_ok=True)
        self.raw = old.lock(['git+https://github.com/lapce/floem?rev=' + revision[:12] + '#' + revision])
        return checkout

    def test_generic_file_tree_and_nested_alias_records(self):
        checkout = self.row['checkout']
        (checkout / 'scripts').mkdir()
        (checkout / 'scripts/tool').write_bytes(b'#!/bin/sh\nexit 0\n')
        (checkout / 'scripts/tool').chmod(0o755)
        (checkout / 'nested/data').mkdir(parents=True)
        (checkout / 'nested/data/item').write_bytes(b'actual target\n')
        self.commit_links({'public-file': 'Cargo.toml', 'public-tree': 'src',
                           'nested/local-tree': 'data', 'executable': 'scripts/tool'})
        result = self.inventory()
        self.assertEqual(result['schema'], 'kle-resolver-relevant-git-inventory-v2')
        self.assertEqual(len(result['aliases']), 4)
        for name, target, mode in [('public-file', 'Cargo.toml', '100644'),
                                    ('public-tree', 'src', '040000'),
                                    ('nested/local-tree', 'nested/data', '040000'),
                                    ('executable', 'scripts/tool', '100755')]:
            with self.subTest(name=name):
                path = str(checkout / name)
                alias = result['aliases'][path]
                self.assertEqual(alias['target'], str(checkout / target))
                self.assertEqual(alias['target_mode'], mode)
                self.assertEqual(alias['blob_oid'], self.run_git(checkout, 'rev-parse', 'HEAD:' + name).decode().strip())
                self.assertEqual(alias['target_oid'], self.run_git(checkout, 'rev-parse', 'HEAD:' + target).decode().strip())
                self.assertEqual(bytes.fromhex(alias['raw_hex']), os.readlink(os.fsencode(checkout / name)))
                self.assertIn(path, result['files'])
                self.assertIn(str(checkout / target), result['directories'] if mode == '040000' else result['files'])
        self.assertFalse(any('/public-tree/' in p or '/local-tree/' in p for p in result['files']))

    def test_committed_target_bytes_not_waived_by_tree_alias(self):
        checkout = self.commit_links({'alias': 'src'})
        (checkout / 'src/lib.rs').write_bytes(b'tampered\n')
        self.reject('tracked source differs')

    def test_committed_file_alias_target_bytes_not_waived(self):
        checkout = self.commit_links({'alias': 'Cargo.toml'})
        (checkout / 'Cargo.toml').write_bytes(b'tampered\n')
        self.reject('tracked source differs')

    def test_link_blob_must_match_raw_readlink(self):
        checkout = self.commit_links({'alias': 'Cargo.toml'})
        (checkout / 'alias').rename(self.root / 'retained-link')
        (checkout / 'alias').symlink_to('src/lib.rs')
        self.reject('symlink blob bytes differ')

    def test_absolute_parent_admin_dot_and_empty_components_rejected(self):
        for target in ('/etc/passwd', '../origin-floem/Cargo.toml',
                       '.git/config', 'src/.git/config', './Cargo.toml', 'src//lib.rs'):
            with self.subTest(target=target):
                self.setUp()
                self.commit_links({'alias': target})
                self.reject('symlink absolute/traversal/admin')

    def test_authorized_src_parent_target_has_full_proof(self):
        checkout = self.commit_links({'alias': 'src/../Cargo.toml'})
        result = self.inventory()
        alias = result['aliases'][str(checkout / 'alias')]
        target = checkout / 'Cargo.toml'
        self.assertEqual(alias['raw_hex'], b'src/../Cargo.toml'.hex())
        self.assertEqual(alias['blob_oid'], self.run_git(checkout, 'rev-parse', 'HEAD:alias').decode().strip())
        self.assertEqual(alias['target'], str(target))
        self.assertEqual(alias['target_mode'], '100644')
        self.assertEqual(alias['target_oid'], self.run_git(checkout, 'rev-parse', 'HEAD:Cargo.toml').decode().strip())
        self.assertEqual(alias['link_identity'], S.identity((checkout / 'alias').lstat()))
        self.assertEqual(alias['target_identity'], S.identity(target.lstat()))
        self.assertEqual(result['files'][str(target)], G.sha(target.read_bytes()))
        self.assertEqual(result['identities'][str(target)], S.identity(target.lstat()))
        self.assertIn(str(checkout / 'src'), result['directories'])
        for location in ('admin', 'database'):
            self.assertIn(str(self.row[location]), result['directories'])
            for oid in (alias['blob_oid'], alias['target_oid']):
                self.assertIn(str(self.row[location] / 'objects' / oid[:2] / oid[2:]), result['files'])

    def test_missing_and_untracked_targets_rejected(self):
        for present in (False, True):
            with self.subTest(untracked_present=present):
                self.setUp()
                checkout = self.commit_links({'alias': 'untracked'})
                if present:
                    (checkout / 'untracked').write_bytes(b'untracked\n')
                self.reject('missing/untracked/chain')

    def test_untracked_tree_target_rejected(self):
        checkout = self.commit_links({'alias': 'untracked'})
        (checkout / 'untracked').mkdir()
        (checkout / 'untracked/item').write_bytes(b'untracked\n')
        self.reject('missing/untracked/chain')

    def test_direct_chain_and_cycle_rejected(self):
        for links in ({'alias': 'other', 'other': 'Cargo.toml'}, {'alias': 'other', 'other': 'alias'}):
            with self.subTest(links=links):
                self.setUp()
                self.commit_links(links)
                self.reject('missing/untracked/chain')

    def test_intermediate_alias_chain_rejected(self):
        self.commit_links({'tree-alias': 'src', 'file-alias': 'tree-alias/lib.rs'})
        self.reject('missing/untracked/chain')

    def test_target_substituted_with_symlink_rejected(self):
        checkout = self.commit_links({'alias': 'Cargo.toml'})
        (checkout / 'Cargo.toml').rename(self.root / 'original-manifest')
        (checkout / 'Cargo.toml').symlink_to(self.root / 'original-manifest')
        self.reject('symlink')

    def test_target_tree_substituted_with_outside_link_rejected(self):
        checkout = self.commit_links({'alias': 'src'})
        (checkout / 'src').rename(self.root / 'outside-src')
        (checkout / 'src').symlink_to(self.root / 'outside-src')
        self.reject('symlink')

    def test_missing_link_rejected(self):
        checkout = self.commit_links({'alias': 'Cargo.toml'})
        (checkout / 'alias').rename(self.root / 'retained-link')
        self.reject()

    def test_missing_actual_tracked_targets_rejected(self):
        for target in ('Cargo.toml', 'src'):
            with self.subTest(target=target):
                self.setUp()
                checkout = self.commit_links({'alias': target})
                (checkout / target).rename(self.root / 'retained-target')
                self.reject()

    def test_tracked_tree_alias_cannot_be_substituted_with_directory(self):
        checkout = self.commit_links({'alias': 'src'})
        (checkout / 'alias').rename(self.root / 'retained-link')
        (checkout / 'alias').mkdir()
        self.reject('selected symlink/submodule')

    def test_executable_target_mode_still_authenticated(self):
        checkout = self.commit_links({'alias': 'src/lib.rs'})
        (checkout / 'src/lib.rs').chmod(0o755)
        self.reject('tracked source differs')

    def test_alias_does_not_allow_untracked_link(self):
        checkout = self.commit_links({'alias': 'src'})
        (checkout / 'untrusted').symlink_to('Cargo.toml')
        self.reject('symlink')

    def test_admin_and_store_still_strict_before_alias(self):
        for location in ('admin', 'database'):
            with self.subTest(location=location):
                self.setUp()
                self.commit_links({'alias': 'src'})
                (self.row[location] / 'untrusted').symlink_to('config')
                events = []
                def seen(event, args):
                    if event == 'subprocess.Popen':
                        events.append(args[1])
                sys.addaudithook(seen)
                self.reject('symlink')
                self.assertFalse(events)

    def test_link_blob_objects_authenticated_in_both_stores(self):
        for location in ('admin', 'database'):
            with self.subTest(location=location):
                self.setUp()
                checkout = self.commit_links({'alias': 'Cargo.toml'})
                oid = self.run_git(checkout, 'rev-parse', 'HEAD:alias').decode().strip()
                path = self.row[location] / 'objects' / oid[:2] / oid[2:]
                path.chmod(0o600)
                data = b'src/lib.rs'
                path.write_bytes(old.zlib.compress(b'blob ' + str(len(data)).encode() + b'\x00' + data))
                self.reject('tree/blob object identity changed')

    def change_second_observation(self, target, replacement):
        checkout = self.commit_links({'alias': target})
        changed, calls = False, 0
        def mutate(event, args):
            nonlocal changed, calls
            if not changed and event == 'subprocess.Popen' and 'config' in args[1]:
                calls += 1
                if calls == 3:
                    changed = True
                    replacement(checkout)
        sys.addaudithook(mutate)
        self.reject('changed during observation|tracked source differs|symlink blob bytes differ')
        self.assertTrue(changed)

    def test_link_identity_only_replacement_between_observations(self):
        def replace(checkout):
            (checkout / 'alias').rename(self.root / 'retained-link')
            (checkout / 'alias').symlink_to('Cargo.toml')
        self.change_second_observation('Cargo.toml', replace)

    def test_target_file_identity_only_replacement_between_observations(self):
        def replace(checkout):
            path = checkout / 'Cargo.toml'
            data = path.read_bytes()
            path.rename(self.root / 'retained-target')
            path.write_bytes(data)
        self.change_second_observation('Cargo.toml', replace)

    def test_target_tree_identity_only_replacement_between_observations(self):
        def replace(checkout):
            path = checkout / 'src'
            path.rename(self.root / 'retained-tree')
            shutil.copytree(self.root / 'retained-tree', path)
        self.change_second_observation('src', replace)

    def test_target_bytes_changed_between_observations(self):
        self.change_second_observation('Cargo.toml', lambda checkout:
                                       (checkout / 'Cargo.toml').write_bytes(b'changed\n'))

    def test_link_bytes_changed_between_observations(self):
        def replace(checkout):
            (checkout / 'alias').rename(self.root / 'retained-link')
            (checkout / 'alias').symlink_to('src')
        self.change_second_observation('Cargo.toml', replace)


class ParentLinkFixtures(unittest.TestCase):
    setUp = old.RealGitFixtures.setUp
    run_git = old.RealGitFixtures.run_git
    repository = old.RealGitFixtures.repository
    inventory = old.RealGitFixtures.inventory
    reject = old.RealGitFixtures.reject
    commit_links = TrackedLinkFixtures.commit_links

    def assert_proof(self, result, name, raw, target_name, mode):
        checkout = self.row['checkout']
        path, target = checkout / name, checkout / target_name
        alias = result['aliases'][str(path)]
        self.assertEqual(alias['raw_hex'], raw.encode().hex())
        self.assertEqual(alias['target'], str(target))
        self.assertEqual(alias['target_mode'], mode)
        self.assertEqual(alias['blob_oid'], self.run_git(checkout, 'rev-parse', 'HEAD:' + name).decode().strip())
        revision_path = 'HEAD:' + target_name if target_name else 'HEAD^{tree}'
        self.assertEqual(alias['target_oid'], self.run_git(checkout, 'rev-parse', revision_path).decode().strip())
        self.assertEqual(alias['link_identity'], S.identity(path.lstat()))
        self.assertEqual(alias['target_identity'], S.identity(target.lstat()))
        self.assertEqual(result['files'][str(path)], G.sha(raw.encode()))
        self.assertEqual(result['identities'][str(path)], S.identity(path.lstat()))
        self.assertEqual(result['sources'][0]['checkout'], str(checkout))
        self.assertEqual(result['sources'][0]['database'], str(self.row['database']))
        for location in ('admin', 'database'):
            for oid in (alias['blob_oid'], alias['target_oid']):
                self.assertIn(str(self.row[location] / 'objects' / oid[:2] / oid[2:]), result['files'])
        if mode == '040000':
            self.assertIn(str(target), result['directories'])
            self.assertFalse(any(p.startswith(str(path) + '/') for p in result['files']))
            rows = self.run_git(checkout, 'ls-tree', '-r', '-z', 'HEAD').split(b'\0')[:-1]
            for row in rows:
                metadata, name_bytes = row.split(b'\t', 1)
                file_mode, _kind, oid = metadata.split(b' ')
                file = checkout / os.fsdecode(name_bytes)
                if file_mode in (b'100644', b'100755') and file.is_relative_to(target):
                    data = file.read_bytes()
                    self.assertEqual(hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\0' + data).hexdigest().encode(), oid)
                    self.assertEqual(result['files'][str(file)], G.sha(data))
                    self.assertEqual(result['identities'][str(file)], S.identity(file.lstat()))
        else:
            self.assertEqual(result['files'][str(target)], G.sha(target.read_bytes()))
            self.assertEqual(result['identities'][str(target)], S.identity(target.lstat()))

    def test_parent_files_license_and_readme(self):
        checkout = self.row['checkout']
        (checkout / 'LICENSE').write_bytes(b'tiny license\n')
        (checkout / 'README.md').write_bytes(b'tiny readme\n')
        self.commit_links({'package/LICENSE': '../LICENSE', 'package/README': '../README.md'})
        result = self.inventory()
        self.assert_proof(result, 'package/LICENSE', '../LICENSE', 'LICENSE', '100644')
        self.assert_proof(result, 'package/README', '../README.md', 'README.md', '100644')

    def test_parent_directory_target(self):
        self.commit_links({'nested/tree': '../src'})
        self.assert_proof(self.inventory(), 'nested/tree', '../src', 'src', '040000')

    def test_sibling_code_two_parent_components(self):
        checkout = self.row['checkout']
        (checkout / 'winit-appkit/src').mkdir(parents=True)
        (checkout / 'winit-appkit/src/notification_center.rs').write_bytes(b'pub fn notification() {}\n')
        raw = '../../winit-appkit/src/notification_center.rs'
        self.commit_links({'winit-uikit/src/notification_center.rs': raw})
        self.assert_proof(self.inventory(), 'winit-uikit/src/notification_center.rs', raw,
                          'winit-appkit/src/notification_center.rs', '100644')

    def test_exact_root_boundary_directory_target(self):
        self.commit_links({'nested/root': '..'})
        self.assert_proof(self.inventory(), 'nested/root', '..', '', '040000')

    def test_exact_root_boundary_then_forward(self):
        raw = '../../src/../Cargo.toml'
        self.commit_links({'a/b/manifest': raw})
        self.assert_proof(self.inventory(), 'a/b/manifest', raw, 'Cargo.toml', '100644')

    def test_repeated_authenticated_push_pop(self):
        raw = 'src/../src/../Cargo.toml'
        self.commit_links({'alias': raw})
        self.assert_proof(self.inventory(), 'alias', raw, 'Cargo.toml', '100644')

    def test_missing_prefix_cannot_be_lexically_eliminated(self):
        for raw in ('missing/../Cargo.toml', '../missing/../Cargo.toml'):
            with self.subTest(raw=raw):
                self.setUp()
                name = 'nested/alias' if raw.startswith('../') else 'alias'
                self.commit_links({name: raw})
                self.reject('missing/untracked/chain')

    def test_actual_untracked_directory_prefix_cannot_be_eliminated(self):
        checkout = self.commit_links({'alias': 'untracked/../Cargo.toml'})
        (checkout / 'untracked').mkdir()
        self.reject('missing/untracked/chain')

    def test_tracked_alias_prefix_cannot_be_eliminated(self):
        self.commit_links({'alias': 'tree-alias/../Cargo.toml', 'tree-alias': 'src'})
        self.reject('missing/untracked/chain')

    def test_untracked_alias_prefix_cannot_be_eliminated(self):
        checkout = self.commit_links({'alias': 'untracked-alias/../Cargo.toml'})
        (checkout / 'untracked-alias').symlink_to('src')
        self.reject('missing/untracked/chain')

    def test_regular_file_prefix_cannot_be_eliminated(self):
        self.commit_links({'alias': 'Cargo.toml/../Cargo.toml'})
        self.reject('missing/untracked/chain')

    def test_escape_then_reentry_still_rejected(self):
        checkout = self.row['checkout']
        for name, raw in (('alias', '../' + checkout.name + '/Cargo.toml'),
                          ('nested/alias', '../../' + checkout.name + '/Cargo.toml')):
            with self.subTest(raw=raw):
                self.setUp()
                self.commit_links({name: raw})
                self.reject('symlink absolute/traversal/admin')

    def test_one_above_root_rejected_at_each_depth(self):
        for name, raw in (('alias', '../Cargo.toml'), ('a/alias', '../../Cargo.toml'),
                          ('a/b/alias', '../../../Cargo.toml')):
            with self.subTest(name=name):
                self.setUp()
                self.commit_links({name: raw})
                self.reject('symlink absolute/traversal/admin')

    def mutate_popped_tree_after_source_checks(self, replacement):
        checkout = self.commit_links({'alias': 'src/../Cargo.toml'})
        changed = False
        def mutate(event, args):
            nonlocal changed
            if not changed and event == 'subprocess.Popen' and 'cat-file' in args[1] and '--batch' in args[1]:
                changed = True
                replacement(checkout)
        sys.addaudithook(mutate)
        self.reject()
        self.assertTrue(changed)

    def test_popped_tracked_tree_missing_after_source_checks(self):
        self.mutate_popped_tree_after_source_checks(lambda checkout:
            (checkout / 'src').rename(self.root / 'retained-src'))

    def test_popped_tracked_tree_alias_after_source_checks(self):
        def replace(checkout):
            (checkout / 'src').rename(self.root / 'retained-src')
            (checkout / 'src').symlink_to(self.root / 'retained-src')
        self.mutate_popped_tree_after_source_checks(replace)

    def test_parent_target_bytes_tamper_rejected(self):
        checkout = self.commit_links({'nested/manifest': '../Cargo.toml'})
        (checkout / 'Cargo.toml').write_bytes(b'tamper\n')
        self.reject('tracked source differs')

    def test_parent_tree_descendant_tamper_rejected(self):
        checkout = self.commit_links({'nested/tree': '../src'})
        (checkout / 'src/lib.rs').write_bytes(b'tamper\n')
        self.reject('tracked source differs')

    def test_parent_executable_mode_tamper_rejected(self):
        checkout = self.commit_links({'nested/code': '../src/lib.rs'})
        (checkout / 'src/lib.rs').chmod(0o755)
        self.reject('tracked source differs')

    def reject_second_observation_identity(self, which):
        checkout = self.commit_links({'alias': 'src/../Cargo.toml'})
        calls, changed = 0, False
        def mutate(event, args):
            nonlocal calls, changed
            if not changed and event == 'subprocess.Popen' and 'config' in args[1]:
                calls += 1
                if calls == 3:
                    changed = True
                    path = checkout / {'target': 'Cargo.toml', 'link': 'alias', 'popped-tree': 'src'}[which]
                    held = self.root / 'retained-identity'
                    path.rename(held)
                    if which == 'target':
                        path.write_bytes(held.read_bytes())
                    elif which == 'link':
                        path.symlink_to('src/../Cargo.toml')
                    else:
                        shutil.copytree(held, path)
        sys.addaudithook(mutate)
        self.reject('changed during observation')
        self.assertTrue(changed)

    def test_parent_target_and_link_second_observation_identity(self):
        for which in ('target', 'link', 'popped-tree'):
            with self.subTest(which=which):
                self.setUp()
                self.reject_second_observation_identity(which)

    def test_parent_target_objects_authenticated_in_both_stores(self):
        for location in ('admin', 'database'):
            with self.subTest(location=location):
                self.setUp()
                checkout = self.commit_links({'nested/manifest': '../Cargo.toml'})
                oid = self.run_git(checkout, 'rev-parse', 'HEAD:Cargo.toml').decode().strip()
                path = self.row[location] / 'objects' / oid[:2] / oid[2:]
                path.chmod(0o600)
                data = b'tampered target object\n'
                path.write_bytes(old.zlib.compress(b'blob ' + str(len(data)).encode() + b'\0' + data))
                self.reject('tree/blob object identity changed')
