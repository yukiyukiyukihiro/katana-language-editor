#!/usr/bin/env bash
# 封印済みフレーム外の直接呼出しも同じ入力を用い、元の引数を保持する。
exec python3 -I -S -B -c '
import os
import sys
from pathlib import Path as _Path
from hashlib import sha256 as _sha256

_entry = _Path(sys.argv[1]).absolute()
_loader = _entry.parents[1] / "prefixedsupport/controller_archive.py"
_raw = _loader.read_bytes()
if _loader.resolve(strict=True) != _loader or _sha256(_raw).hexdigest() != "fd1e051abb3af79ff8ff8356077fe49d09321f44c1a121495b0a4273038e964f":
    raise ValueError("controller loader differs from reviewed source")
_scope = {}
exec(compile(_raw, str(_loader), "exec", dont_inherit=True), _scope)
_source = _scope["assemble"](_entry)
os.execvp("bash", ["bash", "-c", _source, *sys.argv[1:]])
' "$0" "$@"
