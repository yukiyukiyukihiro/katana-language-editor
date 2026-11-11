"""Portable, immutable saved inputs for the SDK MSRV pure units."""

import copy
import hashlib
import json
from pathlib import Path
from pathlib import PurePosixPath
import tomllib


RESOURCES = Path(__file__).resolve().parent / "resources"
RUNTIME_RELATIVE = Path("tmp/acceptance/sdk-msrv-unit/sdk-msrv-unit-port-fix-v2-20261023")


def _sha(raw):
    return hashlib.sha256(raw).hexdigest()


def runtime_directory(repo):
    supplied = Path(repo).absolute()
    root = supplied.resolve(strict=True)
    if root != supplied:
        raise ValueError("fixture repository root must not be a symlink")
    path = root
    for part in RUNTIME_RELATIVE.parts:
        path = path / part
        if path.is_symlink():
            raise ValueError("fixture runtime path contains a symlink")
        path.mkdir(exist_ok=True)
        resolved = path.resolve(strict=True)
        if resolved != path or not resolved.is_relative_to(root):
            raise ValueError("fixture runtime path escapes repository root")
    return path


def _replace_path(value, workspace, target, runtime):
    if value == workspace:
        return str(runtime / "workspace")
    if value == target:
        return str(runtime / "saved-target")
    for marker, replacement in (("/.cargo/registry/src/", runtime / "registry/src"),
                                ("/.cargo/git/checkouts/", runtime / "git/checkouts")):
        index = value.find(marker)
        if index >= 0:
            relative = PurePosixPath(value[index + len(marker):])
            return str(replacement.joinpath(*relative.parts))
    if value.startswith("path+file://"):
        prefix, suffix = value.split("#", 1)
        source_path = prefix[len("path+file://"):]
        if source_path == workspace or source_path.startswith(workspace + "/"):
            mapped = str(runtime / "workspace") + source_path[len(workspace):]
            return "path+" + Path(mapped).as_uri() + "#" + suffix
    if value.startswith(workspace + "/"):
        return str(runtime / "workspace") + value[len(workspace):]
    return value


def _walk(value, pointer, workspace, target, runtime, changes):
    if isinstance(value, dict):
        return {key: _walk(item, pointer + "/" + key.replace("~", "~0").replace("/", "~1"),
                            workspace, target, runtime, changes)
                for key, item in value.items()}
    if isinstance(value, list):
        return [_walk(item, pointer + "/" + str(index), workspace, target, runtime, changes)
                for index, item in enumerate(value)]
    if isinstance(value, str):
        mapped = _replace_path(value, workspace, target, runtime)
        if mapped != value:
            changes.append({"pointer": pointer, "before": value, "after": mapped})
        return mapped
    return value


def _restore(value, pointer, changes):
    replacements = {item["pointer"]: item["before"] for item in changes}
    return _restore_from_map(value, pointer, replacements)


def _restore_from_map(value, pointer, replacements):
    if pointer in replacements:
        return replacements[pointer]
    if isinstance(value, dict):
        return {key: _restore_from_map(item, pointer + "/" + key.replace("~", "~0").replace("/", "~1"), replacements)
                for key, item in value.items()}
    if isinstance(value, list):
        return [_restore_from_map(item, pointer + "/" + str(index), replacements)
                for index, item in enumerate(value)]
    return value


def load_saved_graph(repo, runtime):
    raw = {name: (RESOURCES / name).read_bytes()
           for name in ("metadata.json", "metadata-full.json", "after.toml", "target-cfg.txt")}
    selected = json.loads(raw["metadata.json"])
    full = json.loads(raw["metadata-full.json"])
    workspace = selected["workspace_root"]
    target = selected["target_directory"]
    relocated, pointer_map = {}, {}
    for name, value in (("metadata.json", selected), ("metadata-full.json", full)):
        changes = []
        relocated[name] = _walk(value, "", workspace, target, Path(runtime), changes)
        if _restore(relocated[name], "", changes) != value:
            raise ValueError("saved metadata relocation is not reversible")
        pointer_map[name] = changes
    old_local_ids = {item["id"] for item in selected["packages"] if item.get("source") is None}
    new_local_ids = {item["id"] for item in relocated["metadata.json"]["packages"] if item.get("source") is None}
    id_mapping = {}
    for old_id in old_local_ids:
        prefix, suffix = old_id.split("#", 1)
        file_path = Path(prefix.removeprefix("path+").removeprefix("file://"))
        if file_path.is_relative_to(Path(workspace)):
            mapped = str(Path(runtime) / "workspace") + str(file_path)[len(workspace):]
            new_id = "path+" + Path(mapped).as_uri() + "#" + suffix
        else:
            new_id = old_id
        id_mapping[old_id] = new_id
    if (set(id_mapping.values()) != new_local_ids or len(id_mapping) != len(new_local_ids)
            or not pointer_map["metadata.json"]):
        raise ValueError("workspace package identity relocation is not bijective")
    packages = tomllib.loads(raw["after.toml"].decode()).get("package", [])
    lock = {}
    for package in packages:
        identity = (package["name"], package["version"], package.get("source"))
        if identity in lock:
            raise ValueError("duplicate saved lock identity")
        lock[identity] = package
    return {
        "metadata": relocated["metadata.json"],
        "metadata_full": relocated["metadata-full.json"],
        "lock": lock,
        "target_cfg": raw["target-cfg.txt"].decode(),
        "raw_sha256": {name: _sha(value) for name, value in raw.items()},
        "json_pointers": pointer_map,
        "reverse_equal": True,
        "workspace_local_ids_before": sorted(old_local_ids),
        "workspace_local_ids_after": sorted(new_local_ids),
        "workspace_local_id_bijection": id_mapping,
    }


def save_relocation_evidence(saved, runtime):
    destination = Path(runtime) / "relocation-evidence.json"
    if destination.is_symlink() or not destination.resolve().is_relative_to(Path(runtime).resolve()):
        raise ValueError("relocation evidence path escapes exclusive runtime directory")
    destination.write_text(json.dumps({
        "raw_sha256": saved["raw_sha256"],
        "json_pointers": saved["json_pointers"],
        "workspace_local_id_bijection": saved["workspace_local_id_bijection"],
        "reverse_equal": saved["reverse_equal"],
    }, indent=2, sort_keys=True) + "\n")
    return destination
