"""親ディレクトリ参照の境界と対象ファイルの検証。"""

import zlib


def parent_files_license_and_readme(repo):
    checkout = repo.row['checkout']
    (checkout / 'LICENSE').write_bytes(b'tiny license\n')
    (checkout / 'README.md').write_bytes(b'tiny readme\n')
    repo.commit_links({'package/LICENSE': '../LICENSE', 'package/README': '../README.md'})
    result = repo.inventory()
    repo.assert_proof(result, 'package/LICENSE', '../LICENSE', 'LICENSE', '100644')
    repo.assert_proof(result, 'package/README', '../README.md', 'README.md', '100644')


def parent_directory_target(repo):
    repo.commit_links({'nested/tree': '../src'})
    repo.assert_proof(repo.inventory(), 'nested/tree', '../src', 'src', '040000')


def sibling_code_two_parent_components(repo):
    checkout = repo.row['checkout']
    (checkout / 'winit-appkit/src').mkdir(parents=True)
    (checkout / 'winit-appkit/src/notification_center.rs').write_bytes(b'pub fn notification() {}\n')
    raw = '../../winit-appkit/src/notification_center.rs'
    repo.commit_links({'winit-uikit/src/notification_center.rs': raw})
    repo.assert_proof(repo.inventory(), 'winit-uikit/src/notification_center.rs', raw,
                      'winit-appkit/src/notification_center.rs', '100644')


def exact_root_boundary_directory_target(repo):
    repo.commit_links({'nested/root': '..'})
    repo.assert_proof(repo.inventory(), 'nested/root', '..', '', '040000')


def exact_root_boundary_then_forward(repo):
    raw = '../../src/../Cargo.toml'
    repo.commit_links({'a/b/manifest': raw})
    repo.assert_proof(repo.inventory(), 'a/b/manifest', raw, 'Cargo.toml', '100644')


def repeated_authenticated_push_pop(repo):
    raw = 'src/../src/../Cargo.toml'
    repo.commit_links({'alias': raw})
    repo.assert_proof(repo.inventory(), 'alias', raw, 'Cargo.toml', '100644')


def missing_prefix_cannot_be_lexically_eliminated(repo, raw):
    name = 'nested/alias' if raw.startswith('../') else 'alias'
    repo.commit_links({name: raw})
    repo.reject('missing/untracked/chain')


def actual_untracked_directory_prefix_cannot_be_eliminated(repo):
    checkout = repo.commit_links({'alias': 'untracked/../Cargo.toml'})
    (checkout / 'untracked').mkdir()
    repo.reject('missing/untracked/chain')


def tracked_alias_prefix_cannot_be_eliminated(repo):
    repo.commit_links({'alias': 'tree-alias/../Cargo.toml', 'tree-alias': 'src'})
    repo.reject('missing/untracked/chain')


def untracked_alias_prefix_cannot_be_eliminated(repo):
    checkout = repo.commit_links({'alias': 'untracked-alias/../Cargo.toml'})
    (checkout / 'untracked-alias').symlink_to('src')
    repo.reject('missing/untracked/chain')


def regular_file_prefix_cannot_be_eliminated(repo):
    repo.commit_links({'alias': 'Cargo.toml/../Cargo.toml'})
    repo.reject('missing/untracked/chain')


def escape_then_reentry_still_rejected(repo, name, raw):
    repo.commit_links({name: raw})
    repo.reject('symlink absolute/traversal/admin')


def one_above_root_rejected_at_each_depth(repo, name, raw):
    repo.commit_links({name: raw})
    repo.reject('symlink absolute/traversal/admin')


def parent_target_bytes_tamper_rejected(repo):
    checkout = repo.commit_links({'nested/manifest': '../Cargo.toml'})
    (checkout / 'Cargo.toml').write_bytes(b'tamper\n')
    repo.reject('tracked source differs')


def parent_tree_descendant_tamper_rejected(repo):
    checkout = repo.commit_links({'nested/tree': '../src'})
    (checkout / 'src/lib.rs').write_bytes(b'tamper\n')
    repo.reject('tracked source differs')


def parent_executable_mode_tamper_rejected(repo):
    checkout = repo.commit_links({'nested/code': '../src/lib.rs'})
    (checkout / 'src/lib.rs').chmod(0o755)
    repo.reject('tracked source differs')


def parent_target_objects_authenticated_in_both_stores(repo, location):
    checkout = repo.commit_links({'nested/manifest': '../Cargo.toml'})
    oid = repo.run_git(checkout, 'rev-parse', 'HEAD:Cargo.toml').decode().strip()
    path = repo.row[location] / 'objects' / oid[:2] / oid[2:]
    path.chmod(0o600)
    data = b'tampered target object\n'
    path.write_bytes(zlib.compress(b'blob ' + str(len(data)).encode() + b'\0' + data))
    repo.reject('tree/blob object identity changed')
