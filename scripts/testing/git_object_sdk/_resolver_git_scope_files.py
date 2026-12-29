"""ファイルの同一性、リンクの検証、コミット照合。"""

import hashlib
import os
from pathlib import Path
import re
import stat
from typing import NamedTuple

from ._resolver_git_scope_io import COUNT, OUTPUT, git


class TrackedAlias(NamedTuple):
    path: str
    blob_oid: str
    raw_hex: str
    target: str
    target_mode: str
    target_oid: str
    link_identity: list
    target_identity: list


def link_bytes(path, guard):
    guard.safe(path.parent, True)
    before = path.lstat()
    guard.require(stat.S_ISLNK(before.st_mode), 'selected symlink/submodule link type changed')
    raw = os.readlink(os.fsencode(path))
    after = path.lstat()
    guard.require(identity(before) == identity(after), 'selected symlink changed during readlink')
    guard.require(len(raw) <= OUTPUT, 'selected link byte cap')
    return raw, identity(after)


def check_alias(alias, guard):
    raw, info = link_bytes(Path(alias.path), guard)
    target = guard.safe(Path(alias.target), alias.target_mode == '040000')
    guard.require(raw.hex() == alias.raw_hex and info == alias.link_identity
                  and identity(target.lstat()) == alias.target_identity,
                  'selected symlink/target changed during inventory')
    return raw, info


def selected_files(roots, guard, aliases=None):
    aliases = {} if aliases is None else aliases
    files, identities, directories = {}, {}, {}
    for root in sorted(set(roots)):
        guard.safe(root, True)
        for directory, names, leaves in os.walk(root, followlinks=False, onerror=walk_error):
            directory = guard.safe(Path(directory), True)
            info = directory.lstat()
            directories[str(directory)] = [info.st_dev, info.st_ino, info.st_mode, info.st_uid,
                                            info.st_mtime_ns, info.st_ctime_ns]
            # 認証済みaliasもwalkへ渡さず、実targetの通常tracked証明を別途保持する。
            for name in names[:]:
                path = directory / name
                if str(path) in aliases:
                    names.remove(name)
                    leaves.append(name)
                    continue
                guard.safe(directory / name, True)
            for name in leaves:
                alias = aliases.get(str(directory / name))
                if alias is not None:
                    raw, info = check_alias(alias, guard)
                    files[alias.path] = guard.sha(raw)
                    identities[alias.path] = info
                    guard.require(len(files) <= COUNT, 'selected file count cap')
                    continue
                path = guard.safe(directory / name)
                before = path.lstat()
                raw = guard.read(path)
                after = path.lstat()
                guard.require(identity(before) == identity(after), 'selected file changed during inventory')
                files[str(path)] = guard.sha(raw)
                identities[str(path)] = identity(after)
                guard.require(len(files) <= COUNT, 'selected file count cap')
            guard.require(len(directories) <= COUNT, 'selected directory count cap')
    return files, identities, directories


def walk_error(error):
    raise error


def identity(value):
    return [value.st_dev, value.st_ino, value.st_mode, value.st_uid,
            value.st_size, value.st_mtime_ns, value.st_ctime_ns]


def commit(admin, revision, cwd, guard):
    raw = git(['cat-file', 'commit', revision], cwd, guard, admin)
    digest = hashlib.sha1(b'commit ' + str(len(raw)).encode() + b'\x00' + raw).hexdigest()
    guard.require(digest == revision, 'selected commit object identity changed')
    tree = raw.split(b'\n', 1)[0]
    guard.require(re.fullmatch(b'tree [0-9a-f]{40}', tree) is not None, 'selected commit tree identity')
    return tree[5:]
