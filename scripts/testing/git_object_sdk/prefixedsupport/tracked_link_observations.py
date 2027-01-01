"""二度の観測の間に発生した差し替えの検出。"""

import shutil
import sys


def change_second_observation(repo, target, replacement):
    checkout = repo.commit_links({'alias': target})
    changed, calls = False, 0
    def mutate(event, args):
        nonlocal changed, calls
        if not changed and event == 'subprocess.Popen' and 'config' in args[1]:
            calls += 1
            if calls == 3:
                changed = True
                replacement(checkout)
    sys.addaudithook(mutate)
    repo.reject('changed during observation|tracked source differs|symlink blob bytes differ')
    repo.case.assertTrue(changed)


def link_identity_only_replacement_between_observations(repo):
    def replace(checkout):
        (checkout / 'alias').rename(repo.root / 'retained-link')
        (checkout / 'alias').symlink_to('Cargo.toml')
    change_second_observation(repo, 'Cargo.toml', replace)


def target_file_identity_only_replacement_between_observations(repo):
    def replace(checkout):
        path = checkout / 'Cargo.toml'
        data = path.read_bytes()
        path.rename(repo.root / 'retained-target')
        path.write_bytes(data)
    change_second_observation(repo, 'Cargo.toml', replace)


def target_tree_identity_only_replacement_between_observations(repo):
    def replace(checkout):
        path = checkout / 'src'
        path.rename(repo.root / 'retained-tree')
        shutil.copytree(repo.root / 'retained-tree', path)
    change_second_observation(repo, 'src', replace)


def target_bytes_changed_between_observations(repo):
    change_second_observation(repo, 'Cargo.toml', lambda checkout:
                                   (checkout / 'Cargo.toml').write_bytes(b'changed\n'))


def link_bytes_changed_between_observations(repo):
    def replace(checkout):
        (checkout / 'alias').rename(repo.root / 'retained-link')
        (checkout / 'alias').symlink_to('src')
    change_second_observation(repo, 'Cargo.toml', replace)


def mutate_popped_tree_after_source_checks(repo, replacement):
    checkout = repo.commit_links({'alias': 'src/../Cargo.toml'})
    changed = False
    def mutate(event, args):
        nonlocal changed
        if not changed and event == 'subprocess.Popen' and 'cat-file' in args[1] and '--batch' in args[1]:
            changed = True
            replacement(checkout)
    sys.addaudithook(mutate)
    repo.reject()
    repo.case.assertTrue(changed)


def popped_tracked_tree_missing_after_source_checks(repo):
    mutate_popped_tree_after_source_checks(repo, lambda checkout:
        (checkout / 'src').rename(repo.root / 'retained-src'))


def popped_tracked_tree_alias_after_source_checks(repo):
    def replace(checkout):
        (checkout / 'src').rename(repo.root / 'retained-src')
        (checkout / 'src').symlink_to(repo.root / 'retained-src')
    mutate_popped_tree_after_source_checks(repo, replace)


def reject_second_observation_identity(repo, which):
    checkout = repo.commit_links({'alias': 'src/../Cargo.toml'})
    calls, changed = 0, False
    def mutate(event, args):
        nonlocal calls, changed
        if not changed and event == 'subprocess.Popen' and 'config' in args[1]:
            calls += 1
            if calls == 3:
                changed = True
                path = checkout / {'target': 'Cargo.toml', 'link': 'alias', 'popped-tree': 'src'}[which]
                held = repo.root / 'retained-identity'
                path.rename(held)
                if which == 'target':
                    path.write_bytes(held.read_bytes())
                elif which == 'link':
                    path.symlink_to('src/../Cargo.toml')
                else:
                    shutil.copytree(held, path)
    sys.addaudithook(mutate)
    repo.reject('changed during observation')
    repo.case.assertTrue(changed)


def parent_target_and_link_second_observation_identity(repo, which):
    reject_second_observation_identity(repo, which)
