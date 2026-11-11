"""Job-global create-new lease; never delete another/stale lease."""

from contextlib import contextmanager
import os
from pathlib import Path
import stat
import tempfile

from .contract import NATIVE, require
from .source import packed


def write_lock(descriptor, value):
    with os.fdopen(os.dup(descriptor), "wb") as stream:
        stream.write(packed(value))
        stream.flush()
        os.fsync(stream.fileno())


def release_lock(path, descriptor, owned):
    try:
        current = path.lstat()
        require((current.st_dev, current.st_ino) == (owned.st_dev, owned.st_ino) and
                stat.S_ISREG(current.st_mode), "native lock replaced during child")
        path.unlink()
    finally:
        os.close(descriptor)


@contextmanager
def native_lease(env, sha, run_id, attempt):
    raw = env.get("RUNNER_TEMP", "")
    root = Path(raw)
    require(raw and root.is_absolute() and root.resolve(strict=True) == root and root.is_dir(),
            "RUNNER_TEMP must be canonical existing absolute directory")
    path = root / "kle-d2-native-clipboard.lock"
    flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW
    descriptor = os.open(path, flags, 0o600)
    owned = os.fstat(descriptor)
    try:
        directory = Path(tempfile.mkdtemp(prefix="kle-d2-native-", dir=root))
        info = directory.lstat()
        require(stat.S_ISDIR(info.st_mode) and stat.S_IMODE(info.st_mode) == 0o700 and
                info.st_uid == os.getuid(), "nonprivate session directory")
        receipt = directory / "frames.json"
        require(not receipt.exists() and not receipt.is_symlink(), "frame leaf already exists")
        token = directory.name
        lock = dict(schema="kle.d2.native-copy.lock.v1", session_token=token, checkout_sha=sha,
                    run_id=run_id, run_attempt=attempt, test_id=NATIVE, receipt_path=str(receipt))
        write_lock(descriptor, lock)
        yield dict(env, KLE_D2_NATIVE_LOCK_PATH=str(path), KLE_D2_NATIVE_SESSION_TOKEN=token,
                   KLE_D2_NATIVE_FRAME_RECEIPT=str(receipt)), receipt
    finally:
        # 自分が取得したinode以外は解放せず、所有不明leaseの再利用もしない。
        release_lock(path, descriptor, owned)


def frame_bytes(path):
    info = path.lstat()
    require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1 and info.st_uid == os.getuid(),
            "frame receipt must be owned fresh regular file")
    require(info.st_size <= 8192, "oversized frame receipt")
    descriptor = os.open(path, os.O_RDONLY | os.O_NOFOLLOW)
    with os.fdopen(descriptor, "rb") as stream:
        require(os.fstat(stream.fileno()).st_ino == info.st_ino, "frame receipt replaced")
        return stream.read(8193)
