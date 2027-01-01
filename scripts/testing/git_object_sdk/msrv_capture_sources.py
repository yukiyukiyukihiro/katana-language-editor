"""Registry archive observations for the fixed MSRV context."""

import hashlib
from pathlib import Path
from pathlib import PurePosixPath
import tarfile

from . import msrv_capture_io as IO


def _context():
    from . import msrv_capture_context as C
    return C


def source_inventory(root):
    from . import msrv_capture_io as IO
    observed = IO.tree_files(root)
    if str(root / ".cargo-checksum.json") not in observed:
        raise ValueError("source checksum observation missing")
    relative = {str(Path(path).relative_to(root)): digest for path, digest in observed.items()
                if str(Path(path).relative_to(root)) not in (".cargo-ok", ".cargo-checksum.json")}
    checksum_file = root / ".cargo-checksum.json"
    IO.descriptor(checksum_file, IO.JSON_CAP)
    checksums = IO.loads(checksum_file.read_bytes())
    if not isinstance(checksums, dict) or checksums.get("files") != relative:
        raise ValueError("unknown/modified extracted source inventory; pending without repair")
    return relative, observed


def checksum_observation(root):
    C = _context()
    path = IO.safe_path(root, directory=True) / ".cargo-checksum.json"
    try:
        path.lstat()
    except FileNotFoundError:
        return {"state": "absent"}
    return {"state": "present", "sha256": IO.descriptor(path, IO.JSON_CAP)["sha256"]}


def registry_inventory(root, archive, checksum):
    C = _context()
    root, archive = IO.safe_path(root, directory=True), IO.safe_path(archive)
    if IO.sha(archive) != checksum:
        raise ValueError("archive checksum differs from lock")
    observed = IO.tree_files(root)
    relative = {str(Path(path).relative_to(root)): digest for path, digest in observed.items()
                if Path(path).relative_to(root).as_posix() not in (".cargo-ok", ".cargo-checksum.json")}
    expected, seen, total = {}, set(), 0
    with tarfile.open(archive, mode="r|gz") as stream:
        for index, member in enumerate(stream):
            if index >= IO.FILE_COUNT_CAP:
                raise ValueError("archive member count cap exceeded")
            path = PurePosixPath(member.name)
            if (path.is_absolute() or ".." in path.parts or not path.parts or
                    path.parts[0] != root.name or str(path) != member.name.rstrip("/")):
                raise ValueError("unsafe/noncanonical archive member")
            name = str(PurePosixPath(*path.parts[1:]))
            if name in seen:
                raise ValueError("duplicate archive member")
            seen.add(name)
            if member.isdir():
                continue
            if not member.isfile() or name in (".", ".cargo-ok", ".cargo-checksum.json"):
                raise ValueError("special/reserved archive member")
            total += member.size
            if member.size < 0 or total > IO.RAW_CAP:
                raise ValueError("archive expanded byte cap exceeded")
            digest = hashlib.sha256()
            with stream.extractfile(member) as source:
                for block in iter(lambda: source.read(1024 * 1024), b""):
                    digest.update(block)
            expected[name] = digest.hexdigest()
    if relative != expected:
        raise ValueError("archive/extracted source inventory mismatch")
    state = checksum_observation(root)
    if state["state"] == "present":
        values = IO.loads((root / ".cargo-checksum.json").read_bytes())
        if values != {"package": checksum, "files": expected}:
            raise ValueError("optional checksum JSON mismatches archive/lock")
    if IO.sha(archive) != checksum:
        raise ValueError("archive changed during observation")
    return relative, observed


def source_observations(units):
    C = _context()
    sources, files = {}, {}
    for unit in units:
        package_id = unit["package_id"]
        root = IO.safe_path(Path(unit["manifest_path"]).parent, directory=True)
        if package_id in sources:
            if (sources[package_id]["root"] != str(root) or
                    sources[package_id]["archive"]["sha256"] != unit["checksum"] or
                    unit["source"] != "registry+https://github.com/rust-lang/crates.io-index" or
                    root.name != unit["name"] + "-" + unit["version"]):
                raise ValueError("duplicate package source root disagreement")
            for value in (unit["manifest_path"], unit["target"]["src_path"]):
                if str(IO.safe_path(value)) not in files:
                    raise ValueError("planned source absent from package inventory")
            continue
        if unit["source"] != "registry+https://github.com/rust-lang/crates.io-index":
            raise ValueError("nonregistry plan source unsupported")
        source_base = C.HOME / ".cargo/registry/src"
        if root.parent.parent != source_base or root.name != unit["name"] + "-" + unit["version"]:
            raise ValueError("registry source path disagreement")
        archive = C.HOME / ".cargo/registry/cache" / root.parent.name / (root.name + ".crate")
        archive_digest = IO.sha(archive)
        if archive_digest != unit["checksum"]:
            raise ValueError("archive differs from planned lock checksum")
        relative, observed = registry_inventory(root, archive, unit["checksum"])
        sources[package_id] = {"root": str(root), "archive": {"path": str(archive), "sha256": archive_digest},
                               "files": relative}
        files.update(observed)
        files[str(archive)] = archive_digest
        for path in (unit["manifest_path"], unit["target"]["src_path"]):
            path = IO.safe_path(path)
            if not path.is_relative_to(root) or str(path) not in observed:
                raise ValueError("planned source outside observed package")
    return sources, files
