"""Fixed native MSRV context and source observations, without graph inference."""

import os
import hashlib
from pathlib import Path
from pathlib import PurePosixPath
import re
import tarfile

from . import msrv_capture_io as IO

REPO = Path(__file__).resolve().parents[3]
HOME = Path.home().resolve()
HOST = "aarch64-apple-darwin"
VERSION = "1.95.0"
OWNED_ROOT = REPO / "tmp/acceptance/kle-owned-runtime-build-20261022"
TOOL_BIN = HOME / ".rustup/toolchains" / (VERSION + "-" + HOST) / "bin"
RUSTUP = HOME / ".cargo/bin/rustup"
PROCESS_ARGV = ["/bin/ps", "-axo", "pid=,ppid=,pgid=,uid=,state=,lstart=,ucomm="]
KNOWN_KEYS = frozenset(("HOME", "PATH", "TMPDIR", "LANG", "LC_ALL", "TZ", "USER", "LOGNAME",
                        "CARGO_BUILD_JOBS", "CARGO_NET_OFFLINE", "CARGO_INCREMENTAL",
                        "CARGO_TARGET_DIR", "RUSTUP_TOOLCHAIN", "RUST_TEST_THREADS",
                        "RAYON_NUM_THREADS", "KATANA_AUTHORING_ORACLE_TARGET", "KATANA_REPO",
                        "RUNNER_TEMP", "KLE_GATE_OUTPUT", "KLE_METADATA_OUTPUT", "KLE_NONCOMPETING_RUN"))
BINDING_KEYS = frozenset(("frame_id", "run_id", "freeze_sha256", "generation_sha256",
                          "selection_sha256", "contract_sha256", "source_seal_sha256",
                          "lock_sha256", "controller_sha256", "output_seal_sha256"))


def parse_processes(text):
    rows = {}
    for line in text.splitlines():
        parts = line.split(None, 10)
        if len(parts) != 11 or any(not item.isdecimal() for item in parts[:4]):
            raise ValueError("malformed process facts")
        pid, ppid, pgid, uid = map(int, parts[:4])
        if pid in rows or not re.fullmatch(r"[A-Z][a-z]{2} [A-Z][a-z]{2} \d{1,2} \d{2}:\d{2}:\d{2} \d{4}", " ".join(parts[5:10])):
            raise ValueError("duplicate/invalid process facts")
        rows[pid] = {"pid": pid, "ppid": ppid, "pgid": pgid, "uid": uid,
                     "state": parts[4], "start": " ".join(parts[5:10]), "name": parts[10]}
        if len(rows) > IO.FILE_COUNT_CAP:
            raise ValueError("process fact count cap exceeded")
    if not rows:
        raise ValueError("empty process facts")
    return rows


def bind_topology(rows, claim, producer):
    """OS観測表を純粋照合する。watcherはtimeout group外の親として区別する。"""
    watcher, timeout, group = (claim[key] for key in ("watcher_pid", "timeout_pid", "owned_pgid"))
    if any(type(value) is not int or value <= 1 for value in (watcher, timeout, group)):
        raise ValueError("invalid outer topology identity")
    if len({watcher, timeout, producer["pid"]}) != 3 or group != timeout:
        raise ValueError("timeout must be distinct owned group leader")
    watch, timer, current = rows[watcher], rows[timeout], rows[producer["pid"]]
    if (watch["name"] != "bash" or timer["name"] != "gtimeout" or timer["ppid"] != watcher or
            timer["pgid"] != group or watch["pgid"] == group or
            current["ppid"] != producer["ppid"] or current["pgid"] != producer["pgid"] or
            producer["pgid"] != group):
        raise ValueError("watcher/timeout/producer process facts disagree")
    chain, cursor = [], producer["pid"]
    while cursor != watcher:
        if cursor in chain or len(chain) >= 128:
            raise ValueError("cyclic/oversized producer ancestry")
        row = rows[cursor]
        if (row["pgid"] != group or row["uid"] != producer["uid"] or
                not row["state"] or row["state"][0] not in "RSIDU"):
            raise ValueError("producer ancestry escapes owned group/user")
        chain.append(cursor)
        cursor = row["ppid"]
    if (timeout not in chain or watch["uid"] != producer["uid"] or
            not watch["state"] or watch["state"][0] not in "RSIDU"):
        raise ValueError("timeout is not a live producer ancestor")
    chain.append(watcher)
    return {pid: {key: value for key, value in rows[pid].items() if key != "state"} for pid in chain}


def require_binding(binding):
    if not isinstance(binding, dict) or set(binding) != BINDING_KEYS:
        raise ValueError("binding fields differ from verifier schema")
    for key, value in binding.items():
        if not isinstance(value, str) or not value:
            raise ValueError("invalid binding value")
        if key.endswith("sha256") and not re.fullmatch(r"[0-9a-f]{64}", value):
            raise ValueError("invalid binding digest")


def consumer_paths(consumer, binding):
    fields = {"package_id", "name", "version", "source", "metadata_rust_version", "manifest_path",
              "target", "features", "context", "workspace_root", "workspace_members",
              "root_manifest_path", "source_seal_sha256"}
    if not isinstance(consumer, dict) or set(consumer) != fields:
        raise ValueError("missing/unknown private consumer fields")
    manifest = REPO / "tools/katana-parity-check/Cargo.toml"
    main = manifest.parent / "src/main.rs"
    if (consumer["name"] != "katana-parity-check" or consumer["source"] is not None or
            consumer["context"] != "target" or consumer["workspace_root"] != str(REPO) or
            consumer["manifest_path"] != str(manifest) or
            consumer["root_manifest_path"] != str(REPO / "Cargo.toml") or
            consumer["source_seal_sha256"] != binding["source_seal_sha256"]):
        raise ValueError("consumer local source/frame binding disagreement")
    target, features, members = consumer["target"], consumer["features"], consumer["workspace_members"]
    if (not isinstance(target, dict) or target.get("name") != consumer["name"] or
            target.get("kind") != ["bin"] or target.get("crate_types") != ["bin"] or
            target.get("src_path") != str(main) or target.get("required-features", []) != []):
        raise ValueError("consumer normal ungated bin/main.rs required")
    if (not isinstance(features, list) or not all(isinstance(item, str) for item in features) or
            features != sorted(set(features)) or not isinstance(members, list) or
            not all(isinstance(item, str) for item in members) or
            len(members) != len(set(members)) or consumer["package_id"] not in members):
        raise ValueError("consumer feature/member observation unsupported")
    return (REPO / "Cargo.toml", manifest, main)


def child_environment(environ, child):
    # 未知キーは名前だけを観測し、token/secretを含む値へ一切アクセスしない。
    unknown = {key: "<not-read-or-forwarded>" for key in environ if key not in KNOWN_KEYS}
    if any(key.startswith(("CARGO", "RUST", "KLE_", "KATANA_", "RAYON_")) for key in unknown):
        raise ValueError("unknown compiler/controller environment keys")
    env = {"HOME": str(HOME), "PATH": str(TOOL_BIN) + ":/usr/bin:/bin:/usr/sbin:/sbin",
           "LANG": "C", "LC_ALL": "C", "TZ": "UTC", "CARGO_BUILD_JOBS": "1",
           "CARGO_NET_OFFLINE": "true", "CARGO_INCREMENTAL": "0",
           "CARGO_TARGET_DIR": str(child), "RUSTUP_TOOLCHAIN": VERSION,
           "RUSTC": str(TOOL_BIN / "rustc"), "RUST_TEST_THREADS": "1", "RAYON_NUM_THREADS": "1"}
    return env, unknown


def reject_configs():
    candidates = [parent / ".cargo" / name for parent in (REPO, *REPO.parents)
                  for name in ("config", "config.toml")]
    candidates.extend(HOME / ".cargo" / name for name in ("config", "config.toml"))
    candidates.extend(parent / name for parent in (REPO, *REPO.parents)
                      for name in ("rust-toolchain", "rust-toolchain.toml"))
    if any(os.path.lexists(path) for path in candidates):
        raise ValueError("Cargo/toolchain configuration unsupported")


def parse_version(text, program):
    lines = text.splitlines()
    if not lines or not re.fullmatch(program + r" 1\.95\.0 \([0-9a-f]+ \d{4}-\d{2}-\d{2}\)", lines[0]):
        raise ValueError("tool must be exact stable 1.95.0")
    fields = {}
    for line in lines[1:]:
        if ": " not in line:
            raise ValueError("malformed verbose version")
        key, value = line.split(": ", 1)
        if key in fields:
            raise ValueError("duplicate version field")
        fields[key] = value
    if fields.get("release") != VERSION or fields.get("host") != HOST:
        raise ValueError("version release/host disagreement")
    return fields


def located_binary(text, program):
    expected = TOOL_BIN / program
    if text != str(expected) + "\n":
        raise ValueError("toolchain locator returned alternate binary")
    IO.safe_path(expected)
    if not os.access(expected, os.X_OK):
        raise ValueError("compiler binary is not executable")
    return expected


def check_argv(cargo):
    if str(cargo) != str(TOOL_BIN / "cargo"):
        raise ValueError("alternate Cargo forbidden")
    return [str(cargo), "check", "--workspace", "--all-targets", "--target", HOST,
            "--locked", "--offline", "-j1", "--message-format=json", "-vv"]


def create_child(nonce):
    if not isinstance(nonce, str) or not re.fullmatch(r"[0-9a-f]{32}", nonce):
        raise ValueError("controller nonce must be 32 lower-case hex")
    root = IO.safe_path(OWNED_ROOT, directory=True)
    if root.stat().st_uid != os.getuid():
        raise ValueError("owned root owner mismatch")
    child = root / ("msrv-1.95.0-" + nonce)
    child.mkdir(mode=0o700)
    IO.safe_path(child, directory=True)
    if child.stat().st_uid != os.getuid() or any(child.iterdir()):
        raise ValueError("new target is not owned and empty")
    return {"path": str(child), "created_empty": True, "exclusive": True, "owned": True}


def _source_inventory(root):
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


def source_observations(units):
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
        source_base = HOME / ".cargo/registry/src"
        if (root.parent.parent != source_base or
                root.name != unit["name"] + "-" + unit["version"]):
            raise ValueError("registry source path disagreement")
        archive = HOME / ".cargo/registry/cache" / root.parent.name / (root.name + ".crate")
        archive_digest = IO.sha(archive)
        if archive_digest != unit["checksum"]:
            raise ValueError("archive differs from planned lock checksum")
        relative, observed = registry_inventory(root, archive, unit["checksum"])
        sources[package_id] = {"root": str(root),
                               "archive": {"path": str(archive), "sha256": archive_digest},
                               "files": relative}
        files.update(observed)
        files[str(archive)] = archive_digest
        for path in (unit["manifest_path"], unit["target"]["src_path"]):
            path = IO.safe_path(path)
            if not path.is_relative_to(root) or str(path) not in observed:
                raise ValueError("planned source outside observed package")
    return sources, files


def checksum_observation(root):
    path = IO.safe_path(root, directory=True) / ".cargo-checksum.json"
    try:
        path.lstat()
    except FileNotFoundError:
        return {"state": "absent"}
    return {"state": "present", "sha256": IO.descriptor(path, IO.JSON_CAP)["sha256"]}


def registry_inventory(root, archive, checksum):
    root = IO.safe_path(root, directory=True)
    archive = IO.safe_path(archive)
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


def plan_source_observations(plan, frozen, *, frame=None):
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
                    unit.get("source_seal_sha256") != plan["binding"]["source_seal_sha256"] or
                    "checksum" in unit):
                raise ValueError("catalog git revision/source seal unsupported")
            if frame is not None:
                from .msrv_git_alias import package_projection
                projection = package_projection(frame, package_id, root, frozen)
                observed = projection.source_files
                value = projection.descriptor
                if (value["source_seal_sha256"] != unit["source_seal_sha256"]
                        or unit["source"].rsplit("#", 1)[-1] != value["revision"]):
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
            if package_id in sources:
                if extra[package_id] != sources[package_id]:
                    raise ValueError("catalog required source disagreement")
            else:
                value = {**extra[package_id], "manifest_path": str(paths[0]),
                         "targets": [], "checksum_file": str(root / ".cargo-checksum.json")}
                if package_id in ancillary and {**ancillary[package_id], "targets": []} != value:
                    raise ValueError("catalog package source disagreement")
                ancillary.setdefault(package_id, value)
                ancillary[package_id]["targets"] = sorted(set(ancillary[package_id]["targets"] + [str(paths[1])]))
            files.update(observed)
        else:
            if (unit.get("workspace_root") != str(REPO) or
                    unit.get("source_seal_sha256") != plan["binding"]["source_seal_sha256"]):
                raise ValueError("catalog local source seal mismatch")
            for path in paths:
                if not path.is_relative_to(REPO) or frozen.get(str(path)) != IO.sha(path):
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
            path = str(Path(source["root"]) / ".cargo-checksum.json")
            checksums[path] = checksum_observation(source["root"])
    return sources, ancillary, files, checksums


def git_inventory(root, frozen):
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
