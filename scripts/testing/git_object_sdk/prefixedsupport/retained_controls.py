"""旧版の負例は保存された SHA と照合したバイト列だけを実行する。"""

import hashlib
from types import ModuleType


V2_SHA = "57dcc36e85ff0840754c894781faa1c52582c866f8c78908f348ca6f270af57d"


def control_bytes(source, continuation, expected):
    parts = (source, source.with_name(continuation))
    if any(p.is_symlink() or p.parent.is_symlink() or not p.is_file() for p in parts):
        raise ValueError("missing retained control member")
    raw = b"\n\n".join(p.read_bytes() for p in parts)
    if hashlib.sha256(raw).hexdigest() != expected:
        raise ValueError("retained control differs from original")
    return raw


def generation_bytes(path):
    return control_bytes(path, "generation-receipts.inc", V2_SHA)


def load_generation(path):
    raw = generation_bytes(path)
    original = ModuleType("v2_original_generation")
    original.__file__ = str(path)
    exec(compile(raw, str(path), "exec", dont_inherit=True), vars(original))
    return original
