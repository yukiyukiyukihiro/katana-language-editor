"""A lease uses the same global exclusion as unchanged L, with a distinct grant schema."""

from contextlib import contextmanager
import os
from pathlib import Path
import stat
import tempfile

from .app_contract import grant
from .contract import require
from .lease import release_lock, write_lock


@contextmanager
def app_lease(env, sha, run_id, attempt):
    raw = env.get("RUNNER_TEMP", "")
    root = Path(raw)
    require(raw and root.is_absolute() and root.resolve(strict=True) == root and root.is_dir(),
            "RUNNER_TEMP must be canonical existing absolute directory")
    path = root / "kle-d2-native-clipboard.lock"
    descriptor = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600)
    owned = os.fstat(descriptor)
    try:
        directory = Path(tempfile.mkdtemp(prefix="kle-d2-native-", dir=root))
        directory_info = directory.lstat()
        receipt = directory / "frames.json"
        verify_private(directory, receipt, owned)
        from .native_cases import APP_ID
        token = directory.name
        record = dict(schema="kle.d3.app-native-copy.lock.v1", session_token=token, checkout_sha=sha,
                      run_id=run_id, run_attempt=attempt, test_id=APP_ID, receipt_path=str(receipt))
        grant(record, sha, run_id, attempt, token, str(root))
        write_lock(descriptor, record)
        yield dict(env, KLE_D2_NATIVE_LOCK_PATH=str(path), KLE_D2_NATIVE_SESSION_TOKEN=token,
                   KLE_D2_NATIVE_FRAME_RECEIPT=str(receipt)), receipt, (directory_info.st_dev, directory_info.st_ino)
    finally:
        release_lock(path, descriptor, owned)


def verify_private(directory, receipt, owned):
    info = directory.lstat()
    require(stat.S_ISDIR(info.st_mode) and stat.S_IMODE(info.st_mode) == 0o700 and
            info.st_uid == os.getuid(), "nonprivate A session directory")
    require(stat.S_ISREG(owned.st_mode) and stat.S_IMODE(owned.st_mode) == 0o600 and
            owned.st_uid == os.getuid() and owned.st_nlink == 1, "nonprivate A lock")
    require(not receipt.exists() and not receipt.is_symlink(), "A child already exists")


def app_bytes(path, directory_identity):
    directory = path.parent
    before_dir = directory.lstat()
    validate_session_directory(before_dir, directory_identity)
    info = path.lstat()
    validate_app_child(info, os.getuid())
    descriptor = os.open(path, os.O_RDONLY | os.O_NOFOLLOW)
    with os.fdopen(descriptor, "rb") as stream:
        current = os.fstat(stream.fileno())
        require((current.st_dev, current.st_ino, current.st_mode, current.st_nlink) ==
                (info.st_dev, info.st_ino, info.st_mode, info.st_nlink), "A child replaced before read")
        raw = stream.read(65537)
    after_path, after_dir = path.lstat(), directory.lstat()
    validate_session_directory(after_dir, directory_identity)
    require((after_path.st_dev, after_path.st_ino, after_path.st_mode, after_path.st_nlink, after_path.st_size) ==
            (info.st_dev, info.st_ino, info.st_mode, info.st_nlink, info.st_size) and
            (after_dir.st_dev, after_dir.st_ino) == directory_identity and len(raw) == info.st_size,
            "A child/session path changed during read")
    return raw


def validate_session_directory(info, identity):
    require(stat.S_ISDIR(info.st_mode) and stat.S_IMODE(info.st_mode) == 0o700 and
            (info.st_dev, info.st_ino) == identity, "A session directory identity/mode changed")


def validate_app_child(info, owner_uid):
    require(stat.S_ISREG(info.st_mode) and stat.S_IMODE(info.st_mode) == 0o600 and
            info.st_nlink == 1 and info.st_uid == owner_uid and
            0 < info.st_size <= 65536, "A child must be private fresh regular file within byte limit")
