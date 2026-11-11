"""Resolver-only, local read-only selection; never independent SDK source proof."""

import hashlib
import os
from pathlib import Path
import re
import selectors
import stat
import subprocess
import time
from urllib.parse import parse_qsl, urlsplit
from typing import NamedTuple

COUNT = 100000
GROUPS = 4096
STORES = 16
OUTPUT = 16 * 1024 ** 2
ENV = dict(PATH='/usr/bin:/bin', LC_ALL='C', HOME='/nonexistent',
           GIT_OPTIONAL_LOCKS='0', GIT_CONFIG_NOSYSTEM='1',
           GIT_CONFIG_GLOBAL='/dev/null', GIT_CONFIG_SYSTEM='/dev/null',
           GIT_NO_REPLACE_OBJECTS='1', GIT_NO_LAZY_FETCH='1',
           GIT_TERMINAL_PROMPT='0', GIT_ALLOW_PROTOCOL='')


def git(args, cwd, guard, admin=None, input_data=None):
    command = ['/usr/bin/git', '--no-replace-objects', '-c', 'protocol.allow=never']
    if admin is not None:
        command += ['--git-dir=' + str(admin)]
    guard.require(input_data is None or len(input_data) <= OUTPUT, 'selected Git input cap')
    process = subprocess.Popen([*command, *args], cwd=cwd, env=ENV,
                               stdin=subprocess.DEVNULL if input_data is None else subprocess.PIPE,
                               stdout=subprocess.PIPE, stderr=subprocess.PIPE, close_fds=True,
                               start_new_session=False, bufsize=0)
    deadline = time.monotonic() + 1
    output, errors, sent = bytearray(), bytearray(), 0
    try:
        with selectors.DefaultSelector() as selector:
            for stream in (process.stdout, process.stderr):
                os.set_blocking(stream.fileno(), False)
                selector.register(stream, selectors.EVENT_READ)
            if process.stdin is not None:
                os.set_blocking(process.stdin.fileno(), False)
                if input_data:
                    selector.register(process.stdin, selectors.EVENT_WRITE)
                else:
                    process.stdin.close()
            while selector.get_map():
                remaining = deadline - time.monotonic()
                guard.require(remaining > 0, 'selected Git read deadline')
                for key, _events in selector.select(remaining):
                    stream = key.fileobj
                    if stream is process.stdin:
                        sent += os.write(stream.fileno(), input_data[sent:sent + 65536])
                        if sent == len(input_data):
                            selector.unregister(stream)
                            stream.close()
                        continue
                    block = os.read(stream.fileno(), min(65536, OUTPUT - len(output) - len(errors) + 1))
                    if not block:
                        selector.unregister(stream)
                        stream.close()
                        continue
                    guard.require(len(output) + len(errors) + len(block) <= OUTPUT,
                                  'selected Git streamed output cap')
                    (output if stream is process.stdout else errors).extend(block)
            remaining = deadline - time.monotonic()
            guard.require(remaining > 0, 'selected Git read deadline')
            guard.require(process.wait(timeout=remaining) == 0, 'selected Git read failed')
        return bytes(output)
    finally:
        # この関数が生成した子だけを回収し、外側watcherの停止権限を変更しない。
        if process.poll() is None:
            process.kill()
            process.wait(timeout=1)
        for stream in (process.stdin, process.stdout, process.stderr):
            if stream is not None:
                stream.close()


def children(path, guard):
    guard.safe(path, True)
    result = []
    with os.scandir(path) as entries:
        for entry in entries:
            result.append((entry.name, entry.is_dir(follow_symlinks=False), entry.is_symlink()))
            guard.require(len(result) <= GROUPS, 'Git shallow discovery count cap')
    return sorted(result)


def locked_sources(raw, guard):
    sources = sorted({key[2] for key in guard.package_map(raw) if key[2].startswith('git+')})
    guard.require(0 < len(sources) <= STORES, 'locked Git source count')
    result = []
    for source in sources:
        url = urlsplit(source[4:])
        query = parse_qsl(url.query, keep_blank_values=True, strict_parsing=True)
        guard.require(url.scheme == 'https' and url.hostname and not url.username
                      and not url.password and url.port is None and '%' not in source
                      and not re.search(r'\s', source)
                      and re.fullmatch('[0-9a-f]{40}', url.fragment)
                      and len(query) == 1 and query[0][0] == 'rev'
                      and re.fullmatch('[0-9a-f]{7,40}', query[0][1])
                      and url.fragment.startswith(query[0][1]), 'unsupported locked Git identity')
        name = url.path.rsplit('/', 1)[-1]
        if name.endswith('.git'):
            name = name[:-4]
        guard.require(re.fullmatch('[A-Za-z0-9_-]+', name) is not None, 'Git repository basename')
        result.append((source, url.fragment, name))
    return result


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
