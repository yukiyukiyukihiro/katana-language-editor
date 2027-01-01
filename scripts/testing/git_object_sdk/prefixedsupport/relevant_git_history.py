"""旧版と候補版を、それぞれの保存済み SHA で照合する。"""

import hashlib

from .normal_entry_fixtures import authenticated_bytes


# 同一の部分だけを共有し、差分を含む関数群は各版に保持する。
SECTIONS = {
    'frame_builder.py.data': ('capture', 'parent'),
    'resolver_guard.py.data': ('environment', 'packages', 'scope', 'inventory', 'review',
                               'imports', 'capture', 'postflight', 'commands'),
}
SHARED = {'environment', 'packages', 'imports', 'capture', 'postflight', 'commands'}


def source_members(path):
    yield path
    for section in SECTIONS[path.name]:
        directory = path.parent
        if path.name == 'resolver_guard.py.data' and section in SHARED:
            directory = path.parents[1] / 'shared'
        yield directory / f'{path.name.split(".")[0]}-{section}.inc'


def resource(path, expected):
    if path.name not in SECTIONS:
        return authenticated_bytes(path, expected)
    parts = []
    for member in source_members(path):
        if member.parent.is_symlink() or member.is_symlink() or not member.is_file():
            raise ValueError('invalid retained source member: ' + str(member))
        parts.append(member.read_bytes())
    raw = b'\n\n'.join(parts)
    if hashlib.sha256(raw).hexdigest() != expected:
        raise ValueError('retained source differs from original: ' + str(path))
    return raw
