"""Reconstruct and compare the exact published, consumer and ancillary inputs."""

import hashlib
from pathlib import Path, PurePosixPath
import tarfile

from . import evidence as E
from .msrv_join_observation import checksum_observation, digest, observed, path, receipt


def sources(plan, capture, source_records=None):
    identities = {u["package_id"] for u in plan["units"]}
    if source_records is None:
        source_records = capture["sources"]
    if not isinstance(source_records, dict) or set(source_records) != identities:
        raise ValueError("source identity inventory differs from plan")
    for pid in sorted(identities):
        units = [u for u in plan["units"] if u["package_id"] == pid]
        u = units[0]
        source = source_records[pid]
        root = path(source["root"], directory=True)
        if any(Path(unit["manifest_path"]).parent != root for unit in units):
            raise ValueError("source root/manifest identity mismatch")
        archive = source["archive"]
        receipt(archive)
        if observed(capture, archive["path"], before=True) != u["checksum"] or archive["sha256"] != u["checksum"]:
            raise ValueError("published archive/lock checksum mismatch")
        inventory = {}
        prefix = f"{u['name']}-{u['version']}"
        with tarfile.open(path(archive["path"]), mode="r:*") as stream:
            for member in stream:
                parts = PurePosixPath(member.name)
                if parts.is_absolute() or ".." in parts.parts or not parts.parts or parts.parts[0] != prefix:
                    raise ValueError("archive path escaped package")
                if member.isdir():
                    continue
                if not member.isfile() or len(parts.parts) < 2:
                    raise ValueError("nonregular archive source")
                relative = str(PurePosixPath(*parts.parts[1:]))
                if relative in inventory:
                    raise ValueError("duplicate archive source")
                with stream.extractfile(member) as file:
                    sha = hashlib.sha256()
                    for block in iter(lambda: file.read(1024 * 1024), b""):
                        sha.update(block)
                inventory[relative] = sha.hexdigest()
        if not inventory or source["files"] != inventory:
            raise ValueError("archive/extracted inventory mismatch")
        actual = set()
        for file in root.rglob("*"):
            if file.is_symlink():
                raise ValueError("symlink extracted source")
            if file.is_file():
                actual.add(str(file.relative_to(root)))
        if actual - {".cargo-ok", ".cargo-checksum.json"} != set(inventory):
            raise ValueError("incomplete/extra extracted source files")
        for relative, checksum in inventory.items():
            if observed(capture, root / relative, before=True) != checksum:
                raise ValueError("compile source differs from published archive")
        checksum_file = root / ".cargo-checksum.json"
        checksum_observation(capture, checksum_file, u["checksum"], inventory)
        for unit in units:
            for filename in (unit["manifest_path"], unit["target"]["src_path"]):
                file = path(filename, within=root)
                if str(file.relative_to(root)) not in inventory:
                    raise ValueError("manifest/input absent from archive")


def consumer_sources(plan, capture):
    consumer = plan["consumer"]
    for filename in (consumer["root_manifest_path"], consumer["manifest_path"], consumer["target"]["src_path"]):
        observed(capture, filename, before=True)


def ancillary_sources(plan, capture, *, frame=None):
    required = {u["package_id"] for u in plan["units"]}
    required.add(plan["consumer"]["package_id"])
    grouped = {}
    for unit in plan["ancillary_catalog"]:
        grouped.setdefault(unit["package_id"], []).append(unit)
    supplied = capture.get("ancillary_sources")
    if not isinstance(supplied, dict) or set(supplied) != set(grouped) - required:
        raise ValueError("ancillary source catalog identity inventory mismatch")
    registry_units = [u for units in grouped.values() for u in units if u["source"] == E.REGISTRY and u["package_id"] not in required]
    sources({"units": registry_units}, capture,
            {pid: value for pid, value in supplied.items() if grouped[pid][0]["source"] == E.REGISTRY})
    for pid, units in grouped.items():
        unit = units[0]
        root = path(str(Path(unit["manifest_path"]).parent), directory=True)
        targets = sorted({u["target"]["src_path"] for u in units})
        checksum_file = str(root / ".cargo-checksum.json") if unit["source"] == E.REGISTRY else None
        git_v2 = frame is not None and isinstance(unit["source"], str) and unit["source"].startswith("git+")
        if git_v2:
            from .msrv_git_alias import package_projection
            from .msrv_files import canonical
            projection = package_projection(frame, pid, root, capture["files_before"])
            expected_git = {**projection.descriptor, "targets": targets}
            if (pid not in supplied or canonical(supplied[pid]) != canonical(expected_git)
                    or any(u["source_seal_sha256"] != expected_git["source_seal_sha256"]
                           or u["source"].rsplit("#", 1)[-1] != expected_git["revision"] for u in units)):
                raise ValueError("ancillary independent v2 Git descriptor mismatch")
            for filename, checksum in projection.source_files.items():
                if observed(capture, filename, before=True) != checksum:
                    raise ValueError("ancillary v2 target/source missing or changed")
        if pid not in required:
            expected = {"root": str(root), "manifest_path": unit["manifest_path"],
                        "targets": targets, "checksum_file": checksum_file}
            descriptor = supplied[pid]
            if not isinstance(descriptor, dict):
                raise ValueError("malformed ancillary source descriptor")
            if unit["source"] == E.REGISTRY:
                expected.update(archive=descriptor.get("archive"), files=descriptor.get("files"))
            elif unit["source"] is not None:
                expected.update(source_seal_sha256=unit["source_seal_sha256"], files=descriptor.get("files"))
            if git_v2:
                expected = expected_git
            if descriptor != expected:
                raise ValueError("ancillary source descriptor mismatch")
            if unit["source"] is not None and unit["source"] != E.REGISTRY and not git_v2:
                inventory = descriptor["files"]
                if not isinstance(inventory, dict) or not inventory:
                    raise ValueError("missing frozen git source inventory")
                actual = set()
                for file in root.rglob("*"):
                    relative = file.relative_to(root)
                    if relative.parts[0] == ".git":
                        continue
                    if file.is_symlink():
                        raise ValueError("symlink ancillary git source")
                    if file.is_file():
                        actual.add(str(relative))
                if actual != set(inventory):
                    raise ValueError("ancillary git source inventory differs from full freeze")
                for relative, checksum in inventory.items():
                    if not isinstance(relative, str) or str(PurePosixPath(relative)) != relative or PurePosixPath(relative).is_absolute() or ".." in PurePosixPath(relative).parts:
                        raise ValueError("unsafe frozen git source path")
                    if observed(capture, root / relative, before=True) != digest(checksum):
                        raise ValueError("ancillary git source differs from full freeze")
        for filename in [unit["manifest_path"], *targets]:
            file = path(filename, within=root if unit["source"] is not None else path(plan["consumer"]["workspace_root"], directory=True))
            checksum = observed(capture, file, before=True)
            if unit["source"] == E.REGISTRY:
                inventory = capture["sources"][pid]["files"] if pid in capture["sources"] else supplied[pid]["files"]
                if inventory.get(str(file.relative_to(root))) != checksum:
                    raise ValueError("ancillary source not in required published archive")
            elif unit["source"] is not None:
                if supplied[pid]["files"].get(str(file.relative_to(root))) != checksum:
                    raise ValueError("ancillary git input absent from source freeze")
