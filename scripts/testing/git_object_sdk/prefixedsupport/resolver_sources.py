"""固定の履歴を再構成し、実行中の分割原本と別に検証する。"""

import ast
import hashlib

from .normal_entry_fixtures import authenticated_bytes, authenticated_guard


GUARD_SHA = 'b454ecce6642a4508a9aa57dd457c17ee999e749f73fc6d95ac636b44688beb9'
BEFORE_GUARD = '5c11d31a88adf92689255c865f7abe184040618974e6feae94e99df4a2dfe482'
SCOPE = (
    ('_resolver_git_scope_io.py', 'f3b03d0b3a46e7ba402eec5537706679fb19aba923c7b5f72ebf9cb017b6a788',
     b'"""'),
    ('_resolver_git_scope_objects.py', '36a25f960960ca3c511453cc0e2683097fb280391832e475c27188da85fb286d',
     b'def pointer('),
    ('_resolver_git_scope_files.py', '9632fdfb8237a1928ada267bf80307ef69393628b3210cc8e04a147bde76d738',
     b'class TrackedAlias('),
    ('_resolver_git_scope.py', '91f3715d8fda961cbb3ab66b929d0ce1bfd73ac64b9dfa3f0df48c13787e9014',
     b'def alias_target('),
)


def scope_sources(path, expected):
    sources = {path.with_name(name): authenticated_bytes(path.with_name(name), digest)
               for name, digest, _ in SCOPE}
    original = b'\n\n'.join(raw[raw.index(marker):] for raw, (_, _, marker)
                            in zip(sources.values(), SCOPE, strict=True))
    if hashlib.sha256(original).hexdigest() != expected:
        raise ValueError('resolver Git selection differs from original')
    return original, sources


def guard_sources(path, expected):
    entry = authenticated_bytes(path, GUARD_SHA)
    syntax = ast.parse(entry)
    sections = next(ast.literal_eval(node.value) for node in syntax.body
                    if isinstance(node, ast.Assign) and node.targets[0].id == 'SECTIONS')
    root = path.parents[1] / 'resolver_sections'
    if root.is_symlink() or {p.name for p in root.iterdir()} != {n for n, _ in sections}:
        raise ValueError('resolver section inventory changed')
    sources = {root / name: authenticated_bytes(root / name, digest) for name, digest in sections}
    prefix = entry[:entry.index(b'\n\n\n# ', entry.index(b'def sha(')) + 3]
    suffix = entry[entry.index(b"if __name__ == '__main__':"):]
    current = prefix + b'\n\n'.join(sources.values()) + b'\n\n' + suffix
    # 履歴用には入力読込だけを旧仕様へ戻す。現在の実行経路には適用しない。
    start = current.index(b'    root = read(path)', current.index(b'def _git_scope_helper('))
    end = current.index(b'    require(sha(raw) ==', start)
    original = current[:start] + b'    raw = read(path)\n' + current[end:]
    if hashlib.sha256(original).hexdigest() != expected:
        raise ValueError('resolver guard differs from original')
    return original, current, {path: entry, **sources}


def load_guard(path, expected):
    guard_sources(path, expected)
    return authenticated_guard(path, GUARD_SHA)
