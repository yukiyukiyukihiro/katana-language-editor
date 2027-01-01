#!/usr/bin/env python3
"""受け入れゲート向けに期限付きで監査可能な容量測定を行う。"""

from __future__ import annotations
# -I -S での単独呼出しでも、署名対象と同じ入力だけを読み込む。
from pathlib import Path as _Path
from hashlib import sha256 as _sha256

_entry = _Path(__file__).absolute()
_loader = _entry.parents[1] / "prefixedsupport/controller_archive.py"
_raw = _loader.read_bytes()
if _loader.resolve(strict=True) != _loader or _sha256(_raw).hexdigest() != "fd1e051abb3af79ff8ff8356077fe49d09321f44c1a121495b0a4273038e964f":
    raise ValueError("controller loader differs from reviewed source")
_scope = {}
exec(compile(_raw, str(_loader), "exec", dont_inherit=True), _scope)
_source = _scope["assemble"](_entry)
exec(compile(_source, __file__, "exec", dont_inherit=True))
