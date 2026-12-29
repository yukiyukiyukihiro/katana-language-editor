"""リンク本体と参照先、オブジェクトストアの照合。"""

import os
import sys
import zlib


def prepare_aliases(repo):
    checkout = repo.row['checkout']
    (checkout / 'scripts').mkdir()
    (checkout / 'scripts/tool').write_bytes(b'#!/bin/sh\nexit 0\n')
    (checkout / 'scripts/tool').chmod(0o755)
    (checkout / 'nested/data').mkdir(parents=True)
    (checkout / 'nested/data/item').write_bytes(b'actual target\n')
    repo.commit_links({'public-file': 'Cargo.toml', 'public-tree': 'src',
                       'nested/local-tree': 'data', 'executable': 'scripts/tool'})
    result = repo.inventory()
    repo.case.assertEqual(result['schema'], 'kle-resolver-relevant-git-inventory-v2')
    repo.case.assertEqual(len(result['aliases']), 4)
    return checkout, result


def generic_file_tree_and_nested_alias_records(repo, checkout, result, name, target, mode):
    path = str(checkout / name)
    alias = result['aliases'][path]
    repo.case.assertEqual(alias['target'], str(checkout / target))
    repo.case.assertEqual(alias['target_mode'], mode)
    repo.case.assertEqual(alias['blob_oid'], repo.run_git(checkout, 'rev-parse', 'HEAD:' + name).decode().strip())
    repo.case.assertEqual(alias['target_oid'], repo.run_git(checkout, 'rev-parse', 'HEAD:' + target).decode().strip())
    repo.case.assertEqual(bytes.fromhex(alias['raw_hex']), os.readlink(os.fsencode(checkout / name)))
    repo.case.assertIn(path, result['files'])
    repo.case.assertIn(str(checkout / target), result['directories'] if mode == '040000' else result['files'])


def committed_target_bytes_not_waived_by_tree_alias(repo):
    checkout = repo.commit_links({'alias': 'src'})
    (checkout / 'src/lib.rs').write_bytes(b'tampered\n')
    repo.reject('tracked source differs')


def committed_file_alias_target_bytes_not_waived(repo):
    checkout = repo.commit_links({'alias': 'Cargo.toml'})
    (checkout / 'Cargo.toml').write_bytes(b'tampered\n')
    repo.reject('tracked source differs')


def link_blob_must_match_raw_readlink(repo):
    checkout = repo.commit_links({'alias': 'Cargo.toml'})
    (checkout / 'alias').rename(repo.root / 'retained-link')
    (checkout / 'alias').symlink_to('src/lib.rs')
    repo.reject('symlink blob bytes differ')


def absolute_parent_admin_dot_and_empty_components_rejected(repo, target):
    repo.commit_links({'alias': target})
    repo.reject('symlink absolute/traversal/admin')


def authorized_src_parent_target_has_full_proof(repo):
    checkout = repo.commit_links({'alias': 'src/../Cargo.toml'})
    result = repo.inventory()
    alias = result['aliases'][str(checkout / 'alias')]
    target = checkout / 'Cargo.toml'
    repo.case.assertEqual(alias['raw_hex'], b'src/../Cargo.toml'.hex())
    repo.case.assertEqual(alias['blob_oid'], repo.run_git(checkout, 'rev-parse', 'HEAD:alias').decode().strip())
    repo.case.assertEqual(alias['target'], str(target))
    repo.case.assertEqual(alias['target_mode'], '100644')
    repo.case.assertEqual(alias['target_oid'], repo.run_git(checkout, 'rev-parse', 'HEAD:Cargo.toml').decode().strip())
    repo.case.assertEqual(alias['link_identity'], repo.scope.identity((checkout / 'alias').lstat()))
    repo.case.assertEqual(alias['target_identity'], repo.scope.identity(target.lstat()))
    repo.case.assertEqual(result['files'][str(target)], repo.guard.sha(target.read_bytes()))
    repo.case.assertEqual(result['identities'][str(target)], repo.scope.identity(target.lstat()))
    repo.case.assertIn(str(checkout / 'src'), result['directories'])
    for location in ('admin', 'database'):
        repo.case.assertIn(str(repo.row[location]), result['directories'])
        for oid in (alias['blob_oid'], alias['target_oid']):
            repo.case.assertIn(str(repo.row[location] / 'objects' / oid[:2] / oid[2:]), result['files'])


def missing_and_untracked_targets_rejected(repo, present):
    checkout = repo.commit_links({'alias': 'untracked'})
    if present:
        (checkout / 'untracked').write_bytes(b'untracked\n')
    repo.reject('missing/untracked/chain')


def untracked_tree_target_rejected(repo):
    checkout = repo.commit_links({'alias': 'untracked'})
    (checkout / 'untracked').mkdir()
    (checkout / 'untracked/item').write_bytes(b'untracked\n')
    repo.reject('missing/untracked/chain')


def direct_chain_and_cycle_rejected(repo, links):
    repo.commit_links(links)
    repo.reject('missing/untracked/chain')


def intermediate_alias_chain_rejected(repo):
    repo.commit_links({'tree-alias': 'src', 'file-alias': 'tree-alias/lib.rs'})
    repo.reject('missing/untracked/chain')


def target_substituted_with_symlink_rejected(repo):
    checkout = repo.commit_links({'alias': 'Cargo.toml'})
    (checkout / 'Cargo.toml').rename(repo.root / 'original-manifest')
    (checkout / 'Cargo.toml').symlink_to(repo.root / 'original-manifest')
    repo.reject('symlink')


def target_tree_substituted_with_outside_link_rejected(repo):
    checkout = repo.commit_links({'alias': 'src'})
    (checkout / 'src').rename(repo.root / 'outside-src')
    (checkout / 'src').symlink_to(repo.root / 'outside-src')
    repo.reject('symlink')


def missing_link_rejected(repo):
    checkout = repo.commit_links({'alias': 'Cargo.toml'})
    (checkout / 'alias').rename(repo.root / 'retained-link')
    repo.reject()


def missing_actual_tracked_targets_rejected(repo, target):
    checkout = repo.commit_links({'alias': target})
    (checkout / target).rename(repo.root / 'retained-target')
    repo.reject()


def tracked_tree_alias_cannot_be_substituted_with_directory(repo):
    checkout = repo.commit_links({'alias': 'src'})
    (checkout / 'alias').rename(repo.root / 'retained-link')
    (checkout / 'alias').mkdir()
    repo.reject('selected symlink/submodule')


def executable_target_mode_still_authenticated(repo):
    checkout = repo.commit_links({'alias': 'src/lib.rs'})
    (checkout / 'src/lib.rs').chmod(0o755)
    repo.reject('tracked source differs')


def alias_does_not_allow_untracked_link(repo):
    checkout = repo.commit_links({'alias': 'src'})
    (checkout / 'untrusted').symlink_to('Cargo.toml')
    repo.reject('symlink')


def admin_and_store_still_strict_before_alias(repo, location):
    repo.commit_links({'alias': 'src'})
    (repo.row[location] / 'untrusted').symlink_to('config')
    events = []
    def seen(event, args):
        if event == 'subprocess.Popen':
            events.append(args[1])
    sys.addaudithook(seen)
    repo.reject('symlink')
    repo.case.assertFalse(events)


def link_blob_objects_authenticated_in_both_stores(repo, location):
    checkout = repo.commit_links({'alias': 'Cargo.toml'})
    oid = repo.run_git(checkout, 'rev-parse', 'HEAD:alias').decode().strip()
    path = repo.row[location] / 'objects' / oid[:2] / oid[2:]
    path.chmod(0o600)
    data = b'src/lib.rs'
    path.write_bytes(zlib.compress(b'blob ' + str(len(data)).encode() + b'\x00' + data))
    repo.reject('tree/blob object identity changed')
