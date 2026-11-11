"""Finite, strict file evidence for the fixed acceptance entry."""

import hashlib
import json
import os
from pathlib import Path
import re
import stat

CAP = 128 * 1024 * 1024


def safe(value, directory=False):
    path = Path(value)
    if not path.is_absolute() or str(value) != str(path) or ".." in path.parts:
        raise ValueError("noncanonical absolute evidence path")
    for part in (path, *path.parents):
        if part.is_symlink():
            raise ValueError("symlink evidence path")
    mode = path.stat().st_mode
    if not (stat.S_ISDIR(mode) if directory else stat.S_ISREG(mode)):
        raise ValueError("not regular evidence")
    return path


def read(path):
    path = safe(path)
    if path.stat().st_size > CAP:
        raise ValueError("evidence byte cap")
    with path.open("rb") as stream:
        value = stream.read(CAP + 1)
    if len(value) > CAP:
        raise ValueError("growing evidence byte cap")
    return value


def sha(path):
    return hashlib.sha256(read(path)).hexdigest()


def pairs(items):
    value = {}
    for key, item in items:
        if key in value:
            raise ValueError("duplicate JSON key")
        value[key] = item
    return value


def invalid(value):
    raise ValueError("nonfinite JSON")


def decode(raw):
    return json.loads(raw, object_pairs_hook=pairs, parse_constant=invalid)


def load(path):
    return decode(read(path))


def receipt_json(value):
    return decode(receipt(value))


def canonical(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":"),
                                    allow_nan=False).encode()).hexdigest()


def write(path, raw):
    path = Path(path)
    safe(path.parent, directory=True)
    if len(raw) > CAP:
        raise ValueError("output byte cap")
    flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW
    with os.fdopen(os.open(path, flags, 0o600), "wb") as stream:
        stream.write(raw)
        stream.flush()
        os.fsync(stream.fileno())
    return descriptor(path)


def dump(path, value):
    return write(path, json.dumps(value, sort_keys=True, indent=2,
                                  allow_nan=False).encode() + b"\n")


def descriptor(path):
    return {"path": str(safe(path)), "sha256": sha(path)}


def receipt(value):
    if not isinstance(value, dict) or set(value) != {"path", "sha256"}:
        raise ValueError("raw descriptor shape")
    raw = read(value["path"])
    if hashlib.sha256(raw).hexdigest() != value["sha256"]:
        raise ValueError("raw descriptor changed")
    return raw


def inventory(paths):
    return {str(safe(p)): sha(p) for p in paths}


def walk_error(error):
    raise error


def tree_files(root, exclude_git=False):
    root = safe(root, directory=True)
    result = []
    for directory, directories, names in os.walk(root, followlinks=False, onerror=walk_error):
        if exclude_git and Path(directory) == root:
            directories[:] = [name for name in directories if name != ".git"]
            names = [name for name in names if name != ".git"]
        for name in directories:
            safe(Path(directory) / name, directory=True)
        for name in names:
            result.append(safe(Path(directory) / name))
            if len(result) > 100000:
                raise ValueError("source/receipt file count cap")
    return sorted(result)


def root_sources(repo, output):
    """元 NUL 一覧と shasum 全行から同一集合を独立再導出する。"""
    raw = read(output / "source-paths.sorted.nul")
    if not raw or not raw.endswith(b"\0"):
        raise ValueError("unterminated/empty source inventory")
    names = raw[:-1].split(b"\0")
    if names != sorted(set(names)):
        raise ValueError("unsorted/duplicate source inventory")
    expected = {}
    for name in names:
        text = os.fsdecode(name)
        if any(c in text for c in "\n\r\\"):
            raise ValueError("unsupported native hash escaping")
        path = Path(text)
        path = path if path.is_absolute() else repo / path
        if not path.is_relative_to(repo) or ".." in path.parts:
            raise ValueError("source escapes repo")
        if path.is_dir():
            safe(path, directory=True)
            continue
        safe(path)
        if str(path) in expected:
            raise ValueError("aliased source path")
        expected[str(path)] = sha(path)
    # 元 prepare が追加する frame 内 helper の一行も集合に含める。
    helper = output / "frame/controller/source_freeze.py"
    expected[str(safe(helper))] = sha(helper)
    actual = {}
    for line in read(output / "source.sha256").splitlines():
        match = re.fullmatch(rb"([0-9a-f]{64}) [ *](.+)", line)
        if not match:
            raise ValueError("unsupported native source hash row")
        path = Path(os.fsdecode(match[2]))
        path = path if path.is_absolute() else repo / path
        if str(path) in actual:
            raise ValueError("duplicate native source hash row")
        actual[str(path)] = match[1].decode("ascii")
    if actual != expected:
        raise ValueError("complete local source inventory/hash mismatch")
    return actual


def refs(value):
    result = {}
    if isinstance(value, dict):
        if set(value) == {"path", "sha256"}:
            receipt(value)
            result[value["path"]] = value["sha256"]
        else:
            for item in value.values():
                merge(result, refs(item))
    elif isinstance(value, list):
        for item in value:
            merge(result, refs(item))
    return result


def merge(left, right):
    for key, value in right.items():
        if key in left and left[key] != value:
            raise ValueError("conflicting evidence hash")
        left[key] = value
    return left


def closure(value, within=None):
    result = refs(value)
    seen = set()
    while True:
        if len(result) > 100000:
            raise ValueError("descriptor closure cap")
        if within is not None and any(not Path(p).is_relative_to(within) for p in result):
            raise ValueError("descriptor outside current frame output")
        pending = [p for p in result if p.endswith(".json") and p not in seen]
        if not pending:
            return result
        for path in pending:
            seen.add(path)
            merge(result, refs(receipt_json({"path": path, "sha256": result[path]})))


def seal(path, required, schema="kle-sdk-acceptance-output-seal-v1"):
    if str(path) in required:
        raise ValueError("self-referential seal")
    current = inventory(required)
    if current != required:
        raise ValueError("seal inputs changed")
    return dump(path, {"schema": schema, "files": current})


def verify_seal(path, required):
    value = load(path)
    if (value != {"schema": "kle-sdk-acceptance-output-seal-v1", "files": required}
            or str(path) in required or inventory(required) != required):
        raise ValueError("final seal missing/extraneous/changed evidence")
