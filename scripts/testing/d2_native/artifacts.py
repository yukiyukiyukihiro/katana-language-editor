"""Strict archive bytes from the fixed authenticated GitHub artifact."""

import io
from pathlib import PurePosixPath
import zipfile

from .contract import require
from .source import digest


def archive_files(raw, artifact, *, directories=("raw/", "evidence/")):
    require("sha256:" + digest(raw) == artifact["digest"], "GitHub archive digest mismatch")
    files, seen = {}, set()
    with zipfile.ZipFile(io.BytesIO(raw)) as archive:
        size = 0
        for entry in archive.infolist():
            path = PurePosixPath(entry.filename)
            require(not path.is_absolute() and ".." not in path.parts and "\\" not in entry.filename
                    and path.as_posix() == entry.filename.rstrip("/"), "unsafe artifact path")
            require((entry.external_attr >> 16) & 0o170000 != 0o120000, "symlink artifact")
            require(entry.filename not in seen, "duplicate archive member")
            seen.add(entry.filename)
            if entry.is_dir():
                require(entry.filename in directories, "unexpected artifact directory")
                continue
            size += entry.file_size
            require(size <= 64 * 1024 * 1024, "oversize artifact")
            files[entry.filename] = archive.read(entry)
    return files
