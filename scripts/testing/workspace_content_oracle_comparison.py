"""Compare already validated responses and inspect only the owned fixture tree."""

import os
import stat
from pathlib import Path


def verify_fixture(root: Path, expected):
    files, directories = {}, set()
    for current, children, names in os.walk(root, followlinks=False):
        for name in children + names:
            path = Path(current) / name
            if path.is_symlink():
                raise ValueError("fixture acquired a symbolic link")
        directories.update((Path(current) / name).relative_to(root).as_posix()
                           for name in children)
        for name in names:
            path = Path(current) / name
            if not stat.S_ISREG(path.lstat().st_mode):
                raise ValueError("fixture acquired a non-regular file")
            files[path.relative_to(root).as_posix()] = path.read_bytes()
    if files != dict(expected.expected_file_bytes):
        raise ValueError("fixture files or raw bytes changed")
    if directories != set(expected.expected_directory_names):
        raise ValueError("fixture directories changed")


def compare_responses(case, reference, consumer):
    """Neither matcher results nor regex validity are reconstructed in Python."""
    if reference["status"] != "ok" or reference["unreadable"]:
        raise ValueError("invalid fixed-reference response")
    if case.invalid_regex:
        if (reference["hits"] or consumer["status"] != "invalid_regex"
                or consumer["hits"] or consumer["unreadable"]):
            raise ValueError("invalid-regex domain contract differs")
        return
    if consumer["status"] != "ok" or reference["hits"] != consumer["hits"]:
        raise ValueError("actual host hits differ from the fixed-reference hits")
    diagnostics = consumer["unreadable"]
    expected = [] if not case.query or case.limit == 0 else [
        "00-missing.md", "01-invalid.md", "02-directory.md"]
    if [item["relative_path"] for item in diagnostics] != expected:
        raise ValueError("host read-failure observations differ from the owned fixture")
    if expected and (diagnostics[0]["error_kind"] != "NotFound"
                     or diagnostics[1]["error_kind"] != "InvalidData"):
        raise ValueError("host did not retain the typed missing/UTF-8 errors")
