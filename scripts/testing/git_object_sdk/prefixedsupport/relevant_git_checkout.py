"""選択対象の同一性と選択外へのアクセスを検証。"""

import os
from pathlib import Path
import shutil
import sys

from .relevant_git_repository import lock


def all_four_identities_and_registry_resvg_not_selected(self, repo, G):
    rows = [repo.row, repo.repository('winit', 'lapce'), repo.repository('vger-rs', 'lapce'),
            repo.repository('understory', 'jrmoulton')]
    result = repo.inventory(lock(G, [r['source'] for r in rows] + [repo.row['source']]))
    self.assertEqual([r['source'] for r in result['sources']], sorted(r['source'] for r in rows))
    self.assertEqual({r['commit'] for r in result['sources']}, {r['commit'] for r in rows})
    self.assertFalse(any('resvg' in str(Path(p).relative_to(repo.cache)) for p in result['files']))
    self.assertEqual(result['old_lock_sha256'], G.sha(lock(G, [r['source'] for r in rows] + [repo.row['source']])))


def unrelated_source_and_directory_symlinks_never_opened(self, repo):
    unrelated = repo.cache / 'checkouts/resvg-0123456789abcdef/1234567'
    unrelated.mkdir(parents=True)
    (unrelated / 'README.md').symlink_to('../../README.md')
    (unrelated / 'linked-directory').symlink_to(repo.row['checkout'], target_is_directory=True)
    (repo.cache / 'checkouts/foreign-0123456789abcdef').symlink_to(unrelated, target_is_directory=True)
    events = []
    def seen(event, args):
        if event in ('open', 'os.scandir') and isinstance(args[0], (str, bytes, os.PathLike)):
            events.append(os.fsdecode(args[0]))
    sys.addaudithook(seen)
    self.assertEqual(len(repo.inventory()['sources']), 1)
    self.assertFalse(any(str(unrelated.parent) in p for p in events))


def missing_selected_commit(repo, G):
    repo.raw = lock(G, [repo.row['source'].replace(repo.row['commit'], 'f' * 40).replace(repo.row['commit'][:12], 'f' * 12)])
    repo.reject('missing/ambiguous')


def duplicate_selected_commit_rejected(repo):
    shutil.copytree(repo.row['checkout'], repo.row['checkout'].with_name('duplicate'))
    repo.reject('missing/ambiguous')


def duplicate_cache_group_rejected(repo):
    target = repo.cache / 'checkouts/floem-0000000000000000'
    target.mkdir()
    shutil.copytree(repo.row['checkout'], target / 'duplicate')
    repo.reject('missing/ambiguous')


def mutable_head_rejected(repo):
    (repo.row['checkout'] / 'src/lib.rs').write_bytes(b'pub fn changed() {}\n')
    repo.run_git(repo.row['checkout'], 'add', '.')
    repo.run_git(repo.row['checkout'], 'commit', '-q', '-m', 'unlocked fixture commit')
    repo.reject('missing/ambiguous')


def uncommitted_selected_source_tamper(repo):
    (repo.row['checkout'] / 'src/lib.rs').write_bytes(b'pub fn changed() {}\n')
    repo.reject('tracked source differs')


def selected_source_symlink_rejected(repo):
    (repo.row['checkout'] / 'README.md').symlink_to('Cargo.toml')
    repo.reject('symlink')


def selected_directory_symlink_rejected(repo):
    (repo.row['checkout'] / 'linked').symlink_to('src', target_is_directory=True)
    repo.reject('symlink')


def selected_checkout_symlink_rejected(repo):
    checkout = repo.row['checkout']
    checkout.rename(repo.root / 'moved-checkout')
    checkout.symlink_to(repo.root / 'moved-checkout', target_is_directory=True)
    repo.reject('symlink/type')


def selected_admin_symlink_rejected(repo):
    admin = repo.row['admin']
    admin.rename(repo.root / 'moved-admin')
    admin.symlink_to(repo.root / 'moved-admin', target_is_directory=True)
    repo.reject('symlink')


def selected_origin_identity_mismatch(repo):
    repo.run_git(repo.row['checkout'], 'config', 'remote.origin.url', 'https://example.invalid/unrelated')
    repo.reject('identity mismatch')


def database_missing_selected_commit(repo):
    path = repo.row['database'] / 'objects' / repo.row['commit'][:2] / repo.row['commit'][2:]
    path.rename(path.with_name(path.name + '.retained-missing'))
    repo.reject('Git read failed')
