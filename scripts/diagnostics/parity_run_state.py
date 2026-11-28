"""Durable local state and input identity for parity verification."""

from contextlib import contextmanager
import hashlib
import json
from pathlib import Path
import subprocess


def digest(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def source_identity(root: Path) -> dict:
    def git(*args: str) -> bytes:
        return subprocess.check_output(["git", *args], cwd=root)

    paths = set(git("ls-files", "-z", "--cached", "--others", "--exclude-standard").split(b"\0"))
    files = {}
    for raw in sorted(paths - {b""}):
        name = raw.decode("utf-8", errors="surrogateescape")
        path = root / name
        if path.is_symlink() or (path.exists() and not path.is_file()):
            raise ValueError(f"cannot certify a non-regular source: {name}")
        files[name] = digest(path) if path.is_file() else None
    if not files.get("Cargo.lock"):
        raise ValueError("tracked Cargo.lock is missing")
    return {"head": git("rev-parse", "HEAD").decode("ascii").strip(), "files": files}


def write_json(path: Path, value: dict) -> None:
    temporary = path.with_suffix(".new")
    temporary.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    temporary.replace(path)


@contextmanager
def exclusive(directory: Path):
    # WHY: PIDファイルを削除すると別inodeで二重起動できるため、ロックファイルは保持する。
    import fcntl

    directory.mkdir(parents=True, exist_ok=True)
    with (directory / "run.lock").open("ab") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError as error:
            raise ValueError(f"a parity verification already owns {directory}") from error
        yield lock.fileno()
