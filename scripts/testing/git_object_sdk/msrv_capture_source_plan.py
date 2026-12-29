"""Plan-level source observations, keeping registry and Git sources separate."""

import os
from pathlib import Path
import re

from . import msrv_capture_io as IO
from .msrv_capture_sources import checksum_observation, source_observations


def git_inventory(root, frozen):
    from . import msrv_capture_context as C
    root = IO.safe_path(root, directory=True)
    result = {}
    for directory, directories, names in os.walk(root, followlinks=False, onerror=IO._raise_walk_error):
        if Path(directory) == root:
            directories[:] = [name for name in directories if name != ".git"]
            names = [name for name in names if name != ".git"]
        for name in directories:
            IO.safe_path(Path(directory) / name, directory=True)
        for name in names:
            path = IO.safe_path(Path(directory) / name)
            digest = IO.sha(path)
            if frozen.get(str(path)) != digest:
                raise ValueError("complete git source missing/changed in parent freeze")
            result[str(path)] = digest
            if len(result) > IO.FILE_COUNT_CAP:
                raise ValueError("git source inventory cap exceeded")
    prefix = str(root) + "/"
    frozen_paths = {path for path in frozen if path.startswith(prefix) and
                    Path(path).relative_to(root).parts[0] != ".git"}
    if not result or set(result) != frozen_paths:
        raise ValueError("git source inventory differs from authenticated complete freeze")
    return result


def plan_source_observations(plan, frozen, *, frame=None):
    from . import msrv_capture_context as C
    sources, files = source_observations(plan["units"])
    ancillary, checksums = {}, {}
    catalog = plan["ancillary_catalog"]
    if not isinstance(catalog, list):
        raise ValueError("independently derived ancillary catalog required")
    for unit in catalog:
        package_id = unit["package_id"]
        paths = [IO.safe_path(unit["manifest_path"]), IO.safe_path(unit["target"]["src_path"])]
        root = paths[0].parent
        if isinstance(unit["source"], str) and unit["source"].startswith("git+"):
            if (not re.fullmatch(r"git\+[^\s]+#[0-9a-f]{40}", unit["source"]) or
                    unit.get("source_seal_sha256") != plan["binding"]["source_seal_sha256"] or "checksum" in unit):
                raise ValueError("catalog git revision/source seal unsupported")
            if frame is not None:
                from .msrv_git_alias import package_projection
                projection = package_projection(frame, package_id, root, frozen)
                observed, value = projection.source_files, projection.descriptor
                if (value["source_seal_sha256"] != unit["source_seal_sha256"] or
                        unit["source"].rsplit("#", 1)[-1] != value["revision"]):
                    raise ValueError("catalog Git v2 source seal differs")
            else:
                observed = git_inventory(root, frozen)
                value = {"root": str(root), "manifest_path": str(paths[0]), "targets": [],
                         "checksum_file": None, "source_seal_sha256": unit["source_seal_sha256"],
                         "files": {str(Path(path).relative_to(root)): digest for path, digest in observed.items()}}
            for path in paths:
                if str(path) not in observed:
                    raise ValueError("git catalog input outside complete source freeze")
            if package_id in ancillary and {**ancillary[package_id], "targets": []} != value:
                raise ValueError("catalog git source disagreement")
            ancillary.setdefault(package_id, value)
            ancillary[package_id]["targets"] = sorted(set(ancillary[package_id]["targets"] + [str(paths[1])]))
            from .msrv_files import merge
            merge(files, observed)
        elif unit["source"] is not None:
            extra, observed = source_observations([unit])
            if package_id in sources and extra[package_id] != sources[package_id]:
                raise ValueError("catalog required source disagreement")
            if package_id not in sources:
                value = {**extra[package_id], "manifest_path": str(paths[0]), "targets": [],
                         "checksum_file": str(root / ".cargo-checksum.json")}
                if package_id in ancillary and {**ancillary[package_id], "targets": []} != value:
                    raise ValueError("catalog package source disagreement")
                ancillary.setdefault(package_id, value)
                ancillary[package_id]["targets"] = sorted(set(ancillary[package_id]["targets"] + [str(paths[1])]))
            files.update(observed)
        else:
            if (unit.get("workspace_root") != str(C.REPO) or
                    unit.get("source_seal_sha256") != plan["binding"]["source_seal_sha256"]):
                raise ValueError("catalog local source seal mismatch")
            for path in paths:
                if not path.is_relative_to(C.REPO) or frozen.get(str(path)) != IO.sha(path):
                    raise ValueError("catalog local source absent from complete freeze")
                files[str(path)] = IO.sha(path)
            if package_id != plan["consumer"]["package_id"]:
                value = {"root": str(root), "manifest_path": str(paths[0]), "targets": [], "checksum_file": None}
                if package_id in ancillary and {**ancillary[package_id], "targets": []} != value:
                    raise ValueError("catalog local source disagreement")
                ancillary.setdefault(package_id, value)
                ancillary[package_id]["targets"] = sorted(set(ancillary[package_id]["targets"] + [str(paths[1])]))
    for source in [*sources.values(), *ancillary.values()]:
        if "archive" in source:
            checksums[str(Path(source["root"]) / ".cargo-checksum.json")] = checksum_observation(source["root"])
    return sources, ancillary, files, checksums
