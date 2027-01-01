"""Non-following checks for fixed same-attempt workspace evidence roots."""

import os
import stat
from pathlib import Path

from d2_native.contract import positive, require
from host_effect_github import DOCUMENT_MEMBER


_DOCUMENT_CAPTURE_MEMBER = "collapse-document.json"


def regular_component(path, directory):
    info = path.lstat()
    require(not stat.S_ISLNK(info.st_mode) and
            not getattr(info, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT,
            f"linked or reparse path component: {path}")
    expected = stat.S_ISDIR if directory else stat.S_ISREG
    require(expected(info.st_mode), f"unexpected filesystem type: {path}")


def directory_chain(path):
    require(path.is_absolute() and ".." not in path.parts, "workspace path must be absolute")
    for component in (*reversed(path.parents), path):
        regular_component(component, True)
    return path


def workspace(value):
    require(type(value) is str and value and not any(ord(char) < 32 for char in value),
            "invalid trusted workspace")
    require("." not in value.replace("\\", "/").split("/"), "workspace is not canonical")
    return directory_chain(Path(value))


def roots(value, run_id, attempt):
    positive(run_id)
    positive(attempt)
    base = workspace(value)
    return (base / f"kle-host-source-{run_id}-{attempt}",
            base / f"kle-host-evidence-{run_id}-{attempt}")


def directory(path, *, fresh=False):
    directory_chain(path.parent)
    if fresh:
        require(not os.path.lexists(path), f"destination already exists: {path}")
    else:
        regular_component(path, True)
    return path


def flat_files(path):
    directory(path)
    files = {}
    for member in path.iterdir():
        regular_component(member, False)
        files[member.name] = member.read_bytes()
    return files


def create_files(path, files):
    directory(path, fresh=True)
    require(all(Path(name).name == name and "/" not in name and "\\" not in name
                and ":" not in name and name not in ("", ".", "..") for name in files),
            "unsafe source file basename")
    path.mkdir()
    for name, raw in files.items():
        with (path / name).open("xb") as stream:
            stream.write(raw)


def document_capture_directory(output, *, fresh=False):
    path = directory(output.with_name(f"{output.name}-document"), fresh=fresh)
    require(path.parent.resolve(strict=True) == path.parent, "document capture parent is not canonical")
    return path


def read_document_capture(output):
    path = document_capture_directory(output)
    require({item.name for item in path.iterdir()} == {_DOCUMENT_CAPTURE_MEMBER},
            "collapse document capture root is not exact")
    member = path / _DOCUMENT_CAPTURE_MEMBER
    regular_component(member, False)
    raw = member.read_bytes()
    require(raw, "empty collapse document capture")
    return raw


def check_output(output, *, captured=False, collapse_document=False):
    require(not (captured and collapse_document), "collapse document cannot appear before verification")
    directory(output)
    expected = {"evidence"} if captured else {"evidence", "host-effect-plan.json", "host-effect.json"}
    if collapse_document:
        expected.add(DOCUMENT_MEMBER)
    require({item.name for item in output.iterdir()} == expected, "host-effect root is not exact")
    directory(output / "evidence")
    for name in expected - {"evidence"}:
        regular_component(output / name, False)
