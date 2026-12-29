"""分割された実装と元の単一スクリプトを独立に認証する。"""

import hashlib

from .normal_entry_fixtures import authenticated_bytes
from .resolver_sources import BEFORE_GUARD, GUARD_SHA


BUILDER = {
    'resolver_frame_builder_parent.py': '945c8dac8ffc5bb2614e6c6805bee4a2112842a9047ba815b5b8b6b1b72cb685',
    'resolver_frame_builder_candidate.py': 'e084539fe3c69485b4078f794439705e6b25df691c0891b8929b82642bdd29cb',
    'resolver_frame_builder_runtime.py': '153180babaa36a20bdd04cdba7ebfe90c01946b3d2d46b4b3c9d8a561e135120',
    'resolver_frame_builder_sealing.py': 'b6f9f279b95d08fba98ef297bf173f9b62070df1cd5256679edbe36d25705c31',
    'resolver_frame_builder.py': '99a2ab33fb74d364ba7eacdc08cee45dc72ff4302853aaa8072c43efd1b6fdad',
}


def section(raw, start, end=None):
    first = raw.index(start)
    last = raw.index(end, first) if end else len(raw)
    return raw[first:last].rstrip(b'\n')


def builder_images(sdk, expected):
    sources = {sdk / name: authenticated_bytes(sdk / name, digest)
               for name, digest in BUILDER.items()}
    paths, candidate, runtime, sealing, entry = sources.values()
    # 旧ファイルは照合専用。実行には依存を明示した分割後の原本を使う。
    # 保存版では分割前のcontrollerを直接読んでいた。実行するのは下の sources のみ。
    entry = entry.replace(b'image(CONTROLLER / name, read=g.read)', b'g.read(CONTROLLER / name)')
    sealing = sealing.replace(b'image(CONTROLLER / name, read=g.read)', b'g.read(CONTROLLER / name)')
    header = entry[:entry.index(b'from .prefixedsupport.controller_images')]
    original = header + b'\n' + b'\n\n\n'.join((
        section(paths, b'ROOT ='),
        section(entry, b'def guard(', b'def current_source(').replace(GUARD_SHA.encode(), BEFORE_GUARD.encode()),
        section(candidate, b'def schema_keys(', b'def old_inventory('),
        section(runtime, b'def no_attempt(', b'def bounded_command('),
        section(candidate, b'def old_inventory(', b'def probe('),
        section(entry, b'def capture_candidate(', b'def foreign_gate('),
        section(candidate, b'def probe('),
        section(sealing, b'def controller_inventory(').replace(b'(g, source_files)', b'(g)'),
        section(runtime, b'def bounded_command(').replace(b'foreign_gate(g, bounded_command)', b'foreign_gate(g)'),
        section(entry, b'def prepare_parent('),
    )) + b'\n'
    if hashlib.sha256(original).hexdigest() != expected:
        raise ValueError('candidate builder differs from original')
    return original, sources


def builder_sources(sdk, expected):
    return builder_images(sdk, expected)[1]
