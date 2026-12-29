"""選択された Git 管理領域とオブジェクトストア。"""

import os
from pathlib import Path
import re
import stat

from ._resolver_git_scope_io import STORES, git


def pointer(path, base, cache, guard):
    raw = guard.read(path)
    guard.require(raw.endswith(b'\n') and raw.count(b'\n') == 1, 'Git pointer framing')
    token = raw[:-1].decode('utf-8')
    guard.require(token and '\x00' not in token, 'Git pointer value')
    return pointer_directory(token, base, cache, guard)


def pointer_directory(token, base, allowed, guard):
    path = Path(token)
    current = Path('/') if path.is_absolute() else base
    for part in path.parts:
        if part == '/':
            continue
        current = current.parent if part == '..' else current / part
        guard.safe(current, True)
    guard.require(current.is_relative_to(allowed), 'Git pointer escapes cache')
    return current


def administration(checkout, cache, guard):
    dot = checkout / '.git'
    if stat.S_ISDIR(dot.lstat().st_mode):
        admin = guard.safe(dot, True)
    else:
        raw = guard.read(dot)
        guard.require(raw.startswith(b'gitdir: '), 'unsupported selected gitfile')
        token = raw[8:]
        guard.require(token.endswith(b'\n') and token.count(b'\n') == 1, 'gitfile framing')
        admin = pointer_directory(token[:-1].decode('utf-8'), checkout, cache / 'db', guard)
    common = pointer(admin / 'commondir', admin, cache, guard) if os.path.lexists(admin / 'commondir') else admin
    guard.require(common == admin or common.is_relative_to(cache / 'db'), 'common admin outside db')
    return admin, common


def head(admin, common, guard):
    raw = guard.read(admin / 'HEAD')
    if raw.startswith(b'ref: '):
        reference = raw[5:].decode('ascii').strip()
        guard.require(re.fullmatch(r'refs/heads/[A-Za-z0-9_./-]+', reference)
                      and '..' not in Path(reference).parts, 'unsupported selected HEAD ref')
        path = common / reference
        if os.path.lexists(path):
            raw = guard.read(path)
        else:
            packed = guard.read(common / 'packed-refs')
            rows = [line.split(b' ') for line in packed.splitlines()
                    if not line.startswith((b'#', b'^'))]
            matches = [oid for oid, name in rows if name == reference.encode()]
            guard.require(len(matches) == 1, 'missing/ambiguous selected packed HEAD')
            raw = matches[0] + b'\n'
    guard.require(re.fullmatch(b'[0-9a-f]{40}\n', raw) is not None, 'mutable/invalid selected HEAD')
    return raw[:-1].decode('ascii')


def configs(common, cwd, guard):
    raw = git(['config', '--no-includes', '--file', str(common / 'config'), '--null', '--list'], cwd, guard)
    guard.require(not raw or raw.endswith(b'\x00'), 'Git config framing')
    values = {}
    for item in raw.split(b'\x00')[:-1]:
        key, separator, value = item.partition(b'\n')
        key = key.decode('ascii')
        allowed = key in {'core.bare', 'core.repositoryformatversion', 'core.filemode',
                          'core.ignorecase', 'core.precomposeunicode', 'core.logallrefupdates',
                          'core.autocrlf', 'remote.origin.url', 'remote.origin.fetch'}
        allowed = allowed or bool(re.fullmatch(r'branch\.[A-Za-z0-9_/-]+\.(remote|merge)', key))
        guard.require(allowed and separator, 'unsupported Git config/include/promisor/extension')
        values.setdefault(key, []).append(value.decode('utf-8'))
    guard.require(values.get('core.repositoryformatversion') == ['0']
                  and values.get('core.bare') in (['false'], ['true']), 'Git format/bare config')
    return values


def object_stores(common, cache, guard):
    result, active = set(), set()

    def visit(path):
        guard.safe(path, True)
        guard.require(path not in active, 'object alternate cycle')
        if path in result:
            return
        result.add(path)
        active.add(path)
        guard.require(len(result) <= STORES, 'object alternate count cap')
        alternate = path / 'info/alternates'
        guard.require(not os.path.lexists(path / 'info/http-alternates'), 'HTTP alternates unsupported')
        if os.path.lexists(alternate):
            raw = guard.read(alternate)
            guard.require(raw.endswith(b'\n') and b'\x00' not in raw, 'alternate framing')
            for token in raw.decode('utf-8').splitlines():
                guard.require(token and '"' not in token, 'alternate quoting unsupported')
                target = pointer_directory(token, path, cache / 'db', guard)
                guard.require(target.name == 'objects',
                              'object alternate outside cache db')
                visit(target)
        active.remove(path)

    visit(common / 'objects')
    return sorted(result)
