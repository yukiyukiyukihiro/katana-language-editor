"""追跡対象とチェックアウトを対応させ、変更のない観測だけを返す。"""

import hashlib
import os
from pathlib import Path
import re
import stat

from ._resolver_git_scope_io import COUNT, children, git, locked_sources
from ._resolver_git_scope_objects import administration, configs, head, object_stores
from ._resolver_git_scope_files import (
    TrackedAlias, check_alias, commit, identity, link_bytes, selected_files,
)


def alias_target(relative, data, entries, checkout, root_tree, guard):
    parts = data.split(b'/')
    guard.require(data and not data.startswith(b'/') and b'\x00' not in data
                  and not any(part in (b'', b'.', b'.git') for part in parts),
                  'selected symlink absolute/traversal/admin target')
    guard.require(len(parts) <= COUNT, 'selected link component count cap')
    stack = list(relative.parent.parts)
    for index, part in enumerate(parts):
        if part == b'..':
            guard.require(stack, 'selected symlink absolute/traversal/admin target')
            stack.pop()
            continue
        stack.append(os.fsdecode(part))
        if index < len(parts) - 1:
            # 後でpopするtreeも、文字列だけで消さずcommitと実体を先に照合する。
            entry = entries.get(Path(*stack))
            guard.require(entry is not None and entry[0] == b'040000',
                          'selected symlink missing/untracked/chain intermediate target')
            guard.safe(checkout / Path(*stack), True)
    target_relative = Path(*stack)
    target_entry = entries.get(target_relative) if stack else (b'040000', b'tree', root_tree)
    guard.require(target_entry is not None
                  and target_entry[0] in (b'100644', b'100755', b'040000'),
                  'selected symlink missing/untracked/chain target')
    return target_relative, target_entry


def tracked(checkout, admin, revision, root_tree, cwd, guard):
    raw = git(['ls-tree', '-r', '-t', '-z', '--full-tree', revision], cwd, guard, admin)
    guard.require(raw.endswith(b'\x00'), 'empty/invalid selected Git tree')
    seen, objects, entries = set(), {root_tree: b'tree'}, {}
    for row in raw.split(b'\x00')[:-1]:
        metadata, name = row.split(b'\t', 1)
        mode, kind, oid = metadata.split(b' ')
        relative = Path(os.fsdecode(name))
        guard.require(not relative.is_absolute() and '..' not in relative.parts
                      and '.git' not in relative.parts and relative not in seen
                      and ((mode in (b'100644', b'100755') and kind == b'blob')
                           or (mode == b'040000' and kind == b'tree')
                           or (mode == b'120000' and kind == b'blob')),
                      'selected symlink/submodule/invalid Git tree')
        seen.add(relative)
        guard.require(len(seen) <= COUNT, 'tracked Git file count cap')
        objects[oid] = kind
        entries[relative] = (mode, kind, oid)
        if mode == b'120000':
            continue
        if kind == b'tree':
            guard.safe(checkout / relative, True)
            continue
        path = checkout / relative
        data = guard.read(path)
        digest = hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\x00' + data).hexdigest().encode()
        guard.require(digest == oid and bool(path.stat().st_mode & stat.S_IXUSR) == (mode == b'100755'),
                      'selected tracked source differs from commit')
    batch = git(['cat-file', '--batch'], cwd, guard, admin,
                b''.join(oid + b'\n' for oid in sorted(objects)))
    offset, link_objects = 0, {}
    link_oids = {oid for mode, _kind, oid in entries.values() if mode == b'120000'}
    for oid, kind in sorted(objects.items()):
        end = batch.index(b'\n', offset)
        header = batch[offset:end].split(b' ')
        guard.require(len(header) == 3 and header[:2] == [oid, kind]
                      and re.fullmatch(b'[0-9]+', header[2]), 'Git object batch framing')
        size = int(header[2])
        data = batch[end + 1:end + 1 + size]
        offset = end + size + 2
        guard.require(len(data) == size and batch[offset - 1:offset] == b'\n'
                      and hashlib.sha1(kind + b' ' + str(size).encode() + b'\x00' + data).hexdigest().encode() == oid,
                      'selected tree/blob object identity changed')
        if oid in link_oids:
            link_objects[oid] = data
    guard.require(offset == len(batch), 'Git object batch extra bytes')
    aliases = {}
    for relative, (mode, _kind, oid) in entries.items():
        if mode != b'120000':
            continue
        path = checkout / relative
        data, info = link_bytes(path, guard)
        guard.require(data == link_objects[oid], 'selected symlink blob bytes differ from commit')
        target_relative, target_entry = alias_target(relative, data, entries, checkout, root_tree, guard)
        target_mode, _target_kind, target_oid = target_entry
        target = guard.safe(checkout / target_relative, target_mode == b'040000')
        alias = TrackedAlias(str(path), oid.decode('ascii'), data.hex(), str(target),
                             target_mode.decode('ascii'), target_oid.decode('ascii'),
                             info, identity(target.lstat()))
        check_alias(alias, guard)
        aliases[str(path)] = alias
    return aliases


def observe(raw, cache, guard):
    cache = guard.safe(cache, True)
    checkout_root, database_root = cache / 'checkouts', cache / 'db'
    groups = children(checkout_root, guard)
    guard.safe(database_root, True)
    sources, roots, aliases = [], set(), {}
    for source, revision, basename in locked_sources(raw, guard):
        matches = []
        for group, directory, linked in groups:
            if not re.fullmatch(re.escape(basename) + '-[0-9a-f]{16}', group):
                continue
            guard.require(directory and not linked, 'selected cache group symlink/type')
            parent = checkout_root / group
            for name, is_directory, is_link in children(parent, guard):
                guard.require(is_directory and not is_link, 'selected checkout directory symlink/type')
                checkout = parent / name
                admin, common = administration(checkout, cache, guard)
                if head(admin, common, guard) == revision:
                    matches.append((checkout, admin, common, database_root / group))
        guard.require(len(matches) == 1, 'missing/ambiguous locked Git checkout/commit')
        checkout, admin, common, database = matches[0]
        guard.safe(database, True)
        resources = {checkout, admin, common, database}
        stores = set(object_stores(common, cache, guard)) | set(object_stores(database, cache, guard))
        resources.update(stores)
        resources.update(store.parent for store in stores)
        # Git起動前に、選択済みadmin/store全体のsymlink・特殊ファイルを拒否する。
        selected_files(resources - {checkout}, guard)
        for location in {common, database} | {store.parent for store in stores}:
            for unsupported in ('shallow', 'config.worktree', 'refs/replace', 'info/grafts'):
                guard.require(not os.path.lexists(location / unsupported), 'unsupported mutable/redirected Git store')
            values = configs(location, cache, guard)
            if location == database:
                guard.require(values['core.bare'] == ['true'], 'selected Cargo db must be bare')
            if location == common:
                origin = values.get('remote.origin.url', [])
                guard.require(origin == [database.as_uri()] or (common == database and not origin),
                              'selected origin/cache identity mismatch')
        root_tree = commit(admin, revision, cache, guard)
        database_tree = commit(database, revision, cache, guard)
        checkout_aliases = tracked(checkout, admin, revision, root_tree, cache, guard)
        database_aliases = tracked(checkout, database, revision, database_tree, cache, guard)
        guard.require(checkout_aliases == database_aliases, 'selected symlink checkout/db proof changed')
        aliases.update(checkout_aliases)
        sources.append(dict(source=source, commit=revision, checkout=str(checkout),
                            admin=str(admin), common=str(common), stores=[str(p) for p in sorted(stores)],
                            database=str(database)))
        roots.update(resources)
    files, identities, directories = selected_files(roots, guard, aliases)
    return dict(schema='kle-resolver-relevant-git-inventory-v2', old_lock_sha256=guard.sha(raw),
                sources=sources, files=files, identities=identities, directories=directories,
                aliases={path: alias._asdict() for path, alias in sorted(aliases.items())})


def inventory(raw, cache, guard):
    before = observe(raw, cache, guard)
    guard.require(before == observe(raw, cache, guard), 'selected Git scope changed during observation')
    return before
