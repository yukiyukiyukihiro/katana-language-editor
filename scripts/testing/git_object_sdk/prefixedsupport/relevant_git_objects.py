"""オブジェクトの改変、リンク、再観測を検証。"""

from pathlib import Path
import shutil
import sys
import zlib

from .relevant_git_repository import lock


def commit_object_hash_tamper(repo):
    path = repo.row['admin'] / 'objects' / repo.row['commit'][:2] / repo.row['commit'][2:]
    data = repo.run_git(repo.row['checkout'], 'cat-file', 'commit', repo.row['commit'])
    content = b'commit ' + str(len(data)).encode() + b'\x00' + data
    path.parent.mkdir(exist_ok=True)
    if path.exists():
        path.chmod(0o600)
    path.write_bytes(zlib.compress(content.replace(b'tiny fixture', b'evil fixture')))
    repo.reject('commit object identity changed')


def tree_object_hash_tamper(repo):
    tree = repo.run_git(repo.row['checkout'], 'rev-parse', 'HEAD^{tree}').decode().strip()
    path = repo.row['admin'] / 'objects' / tree[:2] / tree[2:]
    data = repo.run_git(repo.row['checkout'], 'cat-file', 'tree', tree)
    content = b'tree ' + str(len(data)).encode() + b'\x00' + data
    path.parent.mkdir(exist_ok=True)
    if path.exists():
        path.chmod(0o600)
    path.write_bytes(zlib.compress(content.replace(b'Cargo.toml', b'CarGo.toml')))
    (repo.row['checkout'] / 'Cargo.toml').rename(repo.row['checkout'] / 'CarGo.toml')
    repo.reject('tree/blob object identity changed|Git read failed')


def database_blob_object_tamper_rejected(repo):
    oid = repo.run_git(repo.row['checkout'], 'rev-parse', 'HEAD:src/lib.rs').decode().strip()
    path = repo.row['database'] / 'objects' / oid[:2] / oid[2:]
    data = repo.run_git(repo.row['checkout'], 'cat-file', 'blob', oid)
    path.parent.mkdir(exist_ok=True)
    if path.exists():
        path.chmod(0o600)
    changed = data.replace(b'fixture', b'changed')
    path.write_bytes(zlib.compress(b'blob ' + str(len(changed)).encode() + b'\x00' + changed))
    repo.reject('tree/blob object identity changed')


def real_git_output_cap_is_streamed(self, repo, G, S):
    previous = S.OUTPUT
    S.OUTPUT = 32
    try:
        with self.assertRaisesRegex(ValueError, 'streamed output cap'):
            S.git(['config', '--no-includes', '--file', str(repo.row['admin'] / 'config'),
                   '--null', '--list'], repo.cache, G)
    finally:
        S.OUTPUT = previous


def other_revision_in_same_group_symlink_tree_never_opened(self, repo):
    unrelated = repo.row['checkout'].with_name('other-revision')
    repo.run_git(repo.root, 'clone', '-q', '--no-hardlinks', repo.row['database'].as_uri(), str(unrelated))
    (unrelated / 'README.md').symlink_to('Cargo.toml')
    repo.run_git(unrelated, 'add', 'README.md')
    repo.run_git(unrelated, 'commit', '-q', '-m', 'other revision')
    self.assertEqual(len(repo.inventory()['sources']), 1)


def file_tamper_between_observations_rejected(self, repo):
    marker = repo.row['checkout'] / '.cargo-ok'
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
    repo.reject('changed during observation')
    self.assertTrue(changed)


def config_include_and_promisor_rejected(repo):
    (repo.row['admin'] / 'config').write_bytes((repo.row['admin'] / 'config').read_bytes()
                                             + b'[include]\npath = /nonexistent\n')
    repo.reject('config/include/promisor')


def shared_object_store_is_authenticated(self, repo):
    checkout = repo.row['checkout']
    checkout.rename(repo.root / 'unused-original-checkout')
    repo.run_git(repo.root, 'clone', '-q', '--shared', str(repo.row['database']), str(checkout))
    repo.run_git(checkout, 'config', 'remote.origin.url', repo.row['database'].as_uri())
    result = repo.inventory()
    alternates = str(checkout / '.git/objects/info/alternates')
    self.assertIn(alternates, result['files'])
    self.assertIn(str(repo.row['database'] / 'objects'), result['sources'][0]['stores'])


def alternate_escape_rejected(repo):
    info = repo.row['admin'] / 'objects/info/alternates'
    info.write_text(str(repo.root / 'origin-floem/.git/objects') + '\n')
    repo.reject('escapes cache')


def alternate_cycle_rejected(repo):
    info = repo.row['database'] / 'objects/info/alternates'
    info.write_text(str(repo.row['database'] / 'objects') + '\n')
    repo.reject('cycle')


def gitfile_and_common_admin_are_authenticated(self, repo):
    checkout = repo.row['checkout']
    repo.row['admin'].rename(repo.root / 'unused-original-admin')
    admin = repo.row['database'] / 'worktrees/tiny-fixture'
    admin.mkdir(parents=True)
    (admin / 'HEAD').write_text(repo.row['commit'] + '\n')
    (admin / 'commondir').write_text('../..\n')
    (checkout / '.git').write_text('gitdir: ' + str(admin) + '\n')
    result = repo.inventory()
    self.assertIn(str(checkout / '.git'), result['files'])
    self.assertIn(str(Path(result['sources'][0]['admin']) / 'commondir'), result['files'])
    self.assertEqual(result['sources'][0]['common'], str(repo.row['database']))


def committed_symlink_cannot_be_substituted_with_regular_file(repo, G):
    checkout = repo.row['checkout']
    linked = checkout / 'linked'
    linked.symlink_to('Cargo.toml')
    repo.run_git(checkout, 'add', 'linked')
    repo.run_git(checkout, 'commit', '-q', '-m', 'selected committed symlink')
    revision = repo.run_git(checkout, 'rev-parse', 'HEAD').decode().strip()
    shutil.copytree(checkout / '.git/objects', repo.row['database'] / 'objects', dirs_exist_ok=True)
    repo.raw = lock(G, ['git+https://github.com/lapce/floem?rev=' + revision[:12] + '#' + revision])
    linked.rename(repo.root / 'retained-symlink')
    linked.write_bytes(b'Cargo.toml')
    repo.reject('selected symlink/submodule')


def missing_pointer_rejected(repo):
    repo.row['admin'].rename(repo.root / 'unused-admin')
    (repo.row['checkout'] / '.git').write_text('gitdir: /nonexistent\n')
    repo.reject()


def missing_selected_group(repo, G):
    repo.raw = lock(G, [repo.row['source'].replace('/floem?', '/absent?')])
    repo.reject('missing/ambiguous')


def frozen_inventory_detects_admin_and_untracked_changes(self, repo):
    before = repo.inventory()
    (repo.row['admin'] / 'description').write_bytes(b'changed admin\n')
    (repo.row['checkout'] / '.cargo-ok').write_bytes(b'changed untracked\n')
    self.assertNotEqual(before, repo.inventory())
