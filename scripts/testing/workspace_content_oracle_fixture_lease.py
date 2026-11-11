"""Keep an owned fixture while leaf process or I/O ownership is unconfirmed."""

import shutil
import tempfile
from contextlib import contextmanager
from pathlib import Path

from workspace_content_oracle_process import LeafCleanupError


def _remove(path, primary):
    try:
        shutil.rmtree(path)
    except BaseException as error:
        raise RuntimeError(f"comparison: {primary!r}; tempFS cleanup: {error!r}") from primary


@contextmanager
def owned_workspace(frame):
    path = Path(tempfile.mkdtemp(prefix="workspace-content-", dir=frame)).resolve()
    try:
        yield path
    except LeafCleanupError as error:
        if not error.cleanup_complete:
            error.retained_workspace = path
            error.args = (f"{error}; retained workspace: {path}",)
        else:
            _remove(path, error)
        raise
    except BaseException as error:
        _remove(path, error)
        raise
    else:
        _remove(path, None)
