"""Capability-scoped phase records and runner lock ownership."""

import json
import os
import re
import secrets
import stat
from pathlib import Path


def identity(path):
    info = path.lstat()
    if not stat.S_ISDIR(info.st_mode):
        raise ValueError(f"not a real directory: {path}")
    return [info.st_dev, info.st_ino]


def write(path, value):
    temporary = path.with_name(path.name + ".new")
    with temporary.open("x", encoding="utf-8") as stream:
        json.dump(value, stream, sort_keys=True)
        stream.write("\n")
    temporary.replace(path)


def read(path):
    if not stat.S_ISREG(path.lstat().st_mode):
        raise ValueError(f"not a regular record: {path}")
    return json.loads(path.read_text(encoding="utf-8"))


def create(directory):
    root = Path(directory).absolute()
    root_id = identity(root)
    if list(root.iterdir()):
        raise ValueError("IPC directory is not empty")
    if os.name == "posix":
        info = root.stat()
        if info.st_uid != os.getuid() or stat.S_IMODE(info.st_mode) != 0o700:
            raise ValueError("IPC directory must be private and owned")
    token = secrets.token_hex(32)
    write(root / "owner.json", {"token": token, "identity": root_id})
    return token


def validate(directory, token):
    root = Path(directory).absolute()
    owner = read(root / "owner.json")
    if (not re.fullmatch(r"[0-9a-f]{64}", token)
            or owner != {"token": token, "identity": identity(root)}):
        raise ValueError("IPC capability/identity mismatch")
    return root


def phase_path(root, phase):
    if not re.fullmatch(r"[1-9][0-9]*", phase):
        raise ValueError("invalid phase identity")
    path = root / phase
    identity(path)
    owner = read(path / "owner.json")
    if owner != {"identity": identity(path), "root": identity(root)}:
        raise ValueError("phase identity mismatch")
    return path


def prepare(root, phase):
    if not re.fullmatch(r"[1-9][0-9]*", phase):
        raise ValueError("invalid phase identity")
    path = root / phase
    path.mkdir(mode=0o700)
    write(path / "owner.json", {"identity": identity(path), "root": identity(root)})


def request(root, phase, code):
    if code not in (130, 143):
        raise ValueError("invalid stop request")
    path = phase_path(root, phase) / "stop.json"
    if not path.exists():
        write(path, code)
    elif read(path) not in (130, 143):
        raise ValueError("invalid existing stop request")


def check(root, phase):
    path = phase_path(root, phase)
    record = read(path / "result.json")
    if record.get("cleanup_complete") is not True or record.get("direct_child_waited") is not True:
        raise ValueError(f"phase cleanup uncertain: {record}")
    registration = read(path / "identity.json")
    if (not record.get("identity") or not record.get("launcher")
            or record.get("registration") != "complete"
            or registration.get("identity") != record["identity"]
            or registration.get("launcher") != record["launcher"]):
        raise ValueError("phase result does not match registered ownership")
    return record


def acquire(root, directory, token):
    path = Path(directory).absolute()
    try:
        path.mkdir()
    except FileExistsError:
        write(root / "lock.json", {"state": "none"})
        return False
    record = {"state": "owned", "path": str(path), "identity": identity(path),
              "token": token}
    write(path / "owner.json", record)
    write(root / "lock.json", record)
    return True


def validate_lock(record, token):
    if record == {"state": "none"}:
        return None
    path = Path(record["path"])
    if (record.get("state") != "owned" or record.get("token") != token
            or identity(path) != record["identity"]
            or read(path / "owner.json") != record
            or {item.name for item in path.iterdir()} != {"owner.json"}):
        raise ValueError("lock ownership uncertain; retaining lock")
    return path


def remove_lock(path):
    (path / "owner.json").unlink()
    path.rmdir()


def release(root, token):
    path = validate_lock(read(root / "lock.json"), token)
    if path is not None:
        remove_lock(path)
    write(root / "lock.json", {"state": "none"})


def dispose(root, allow_owned_lock=False):
    allowed = {"owner.json", "lock.json"}
    phases = []
    for item in root.iterdir():
        if item.name in allowed:
            read(item)
        else:
            path = phase_path(root, item.name)
            check(root, item.name)
            names = {p.name for p in path.iterdir()}
            if not names <= {"owner.json", "identity.json", "stop.json", "result.json"}:
                raise ValueError("unknown IPC contents; retaining diagnostics")
            for name in names:
                read(path / name)
            phases.append(path)
    lock = root / "lock.json"
    if lock.exists() and not allow_owned_lock and read(lock) != {"state": "none"}:
        raise ValueError("lock still owned; retaining IPC")
    for path in phases:
        for item in path.iterdir():
            item.unlink()
        path.rmdir()
    for item in root.iterdir():
        item.unlink()
    root.rmdir()


def finalize(root, token):
    lock = root / "lock.json"
    record = read(lock) if lock.exists() else {"state": "none"}
    path = validate_lock(record, token)
    # IPC の回収が不確実なら、最後の所有証拠である lock は先に解放しない。
    dispose(root, allow_owned_lock=True)
    if path is not None:
        if validate_lock(record, token) != path:
            raise ValueError(f"lock changed after IPC cleanup: {record}")
        remove_lock(path)
