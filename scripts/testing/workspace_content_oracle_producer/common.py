"""Fixed private policy and exclusive evidence encoding."""

import hashlib
import json
import math
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
OUTPUT = ROOT / "tmp/acceptance/oracle-producer-20261022"
TOOLCHAIN = "1.99.1"
CONTEXT_KEYS = {
    "root", "frame", "controller_pid", "stage_pgid", "run_nonce",
    "deadline_monotonic", "toolchain", "source_snapshot_sha256",
    "source_freeze_sha256", "root_lock_sha256", "oracle_lock_sha256",
}


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"),
                      ensure_ascii=True, allow_nan=False).encode("ascii")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def file_sha(path):
    value = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for block in iter(lambda: stream.read(65536), b""):
            value.update(block)
    return value.hexdigest()


def unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate evidence field")
        result[key] = value
    return result


def decode(data):
    return json.loads(data, object_pairs_hook=unique,
                      parse_constant=lambda value: (_ for _ in ()).throw(
                          ValueError("nonfinite JSON constant")))


def write_json(path, value):
    with Path(path).open("xb") as stream:
        stream.write(canonical(value) + b"\n")
        stream.flush()


def remaining(deadline):
    if (type(deadline) not in (int, float) or not math.isfinite(deadline)
            or deadline <= time.monotonic()):
        raise TimeoutError("controller deadline expired or invalid")
    return deadline - time.monotonic()


def fixed_frame(root, frame):
    root = Path(root)
    if root != ROOT or root.resolve(strict=True) != root:
        raise ValueError("producer requires the fixed canonical root")
    frame = Path(frame)
    if (frame.parent != OUTPUT or not frame.name.startswith("frame-")
            or frame.resolve(strict=True) != frame or not frame.is_dir()):
        raise ValueError("producer requires a fresh canonical frame under OUTPUT")
    return root, frame
