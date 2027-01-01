"""Fixed native MSRV context and strict boundary adapters."""

import os
from pathlib import Path
import re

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
                        "CARGO_TARGET_DIR", "RUSTUP_TOOLCHAIN", "RUST_TEST_THREADS", "RAYON_NUM_THREADS",
                        "KATANA_AUTHORING_ORACLE_TARGET", "KATANA_REPO", "RUNNER_TEMP",
                        "KLE_GATE_OUTPUT", "KLE_METADATA_OUTPUT", "KLE_NONCOMPETING_RUN"))
BINDING_KEYS = frozenset(("frame_id", "run_id", "freeze_sha256", "generation_sha256", "selection_sha256",
                          "contract_sha256", "source_seal_sha256", "lock_sha256", "controller_sha256",
                          "output_seal_sha256"))


def parse_processes(text):
    rows = {}
    for line in text.splitlines():
        parts = line.split(None, 10)
        if len(parts) != 11 or any(not item.isdecimal() for item in parts[:4]):
            raise ValueError("malformed process facts")
        pid, ppid, pgid, uid = map(int, parts[:4])
        start = " ".join(parts[5:10])
        if pid in rows or not re.fullmatch(r"[A-Z][a-z]{2} [A-Z][a-z]{2} \d{1,2} \d{2}:\d{2}:\d{2} \d{4}", start):
            raise ValueError("duplicate/invalid process facts")
        rows[pid] = {"pid": pid, "ppid": ppid, "pgid": pgid, "uid": uid,
                     "state": parts[4], "start": start, "name": parts[10]}
        if len(rows) > IO.FILE_COUNT_CAP:
            raise ValueError("process fact count cap exceeded")
    if not rows:
        raise ValueError("empty process facts")
    return rows


def bind_topology(rows, claim, producer):
    watcher, timeout, group = (claim[key] for key in ("watcher_pid", "timeout_pid", "owned_pgid"))
    if any(type(value) is not int or value <= 1 for value in (watcher, timeout, group)):
        raise ValueError("invalid outer topology identity")
    if len({watcher, timeout, producer["pid"]}) != 3 or group != timeout:
        raise ValueError("timeout must be distinct owned group leader")
    watch, timer, current = rows[watcher], rows[timeout], rows[producer["pid"]]
    if (watch["name"] != "bash" or timer["name"] != "gtimeout" or timer["ppid"] != watcher or
            timer["pgid"] != group or watch["pgid"] == group or current["ppid"] != producer["ppid"] or
            current["pgid"] != producer["pgid"] or producer["pgid"] != group):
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
        if not isinstance(value, str) or not value or (key.endswith("sha256") and not re.fullmatch(r"[0-9a-f]{64}", value)):
            raise ValueError("invalid binding value")


def consumer_paths(consumer, binding):
    fields = {"package_id", "name", "version", "source", "metadata_rust_version", "manifest_path", "target",
              "features", "context", "workspace_root", "workspace_members", "root_manifest_path", "source_seal_sha256"}
    if not isinstance(consumer, dict) or set(consumer) != fields:
        raise ValueError("missing/unknown private consumer fields")
    manifest, main = REPO / "tools/katana-parity-check/Cargo.toml", REPO / "tools/katana-parity-check/src/main.rs"
    if (consumer["name"] != "katana-parity-check" or consumer["source"] is not None or consumer["context"] != "target" or
            consumer["workspace_root"] != str(REPO) or consumer["manifest_path"] != str(manifest) or
            consumer["root_manifest_path"] != str(REPO / "Cargo.toml") or consumer["source_seal_sha256"] != binding["source_seal_sha256"]):
        raise ValueError("consumer local source/frame binding disagreement")
    target, features, members = consumer["target"], consumer["features"], consumer["workspace_members"]
    if (not isinstance(target, dict) or target.get("name") != consumer["name"] or target.get("kind") != ["bin"] or
            target.get("crate_types") != ["bin"] or target.get("src_path") != str(main) or target.get("required-features", []) != []):
        raise ValueError("consumer normal ungated bin/main.rs required")
    if (not isinstance(features, list) or not all(isinstance(item, str) for item in features) or features != sorted(set(features)) or
            not isinstance(members, list) or not all(isinstance(item, str) for item in members) or len(members) != len(set(members)) or
            consumer["package_id"] not in members):
        raise ValueError("consumer feature/member observation unsupported")
    return REPO / "Cargo.toml", manifest, main


def child_environment(environ, child):
    unknown = {key: "<not-read-or-forwarded>" for key in environ if key not in KNOWN_KEYS}
    if any(key.startswith(("CARGO", "RUST", "KLE_", "KATANA_", "RAYON_")) for key in unknown):
        raise ValueError("unknown compiler/controller environment keys")
    return ({"HOME": str(HOME), "PATH": str(TOOL_BIN) + ":/usr/bin:/bin:/usr/sbin:/sbin", "LANG": "C", "LC_ALL": "C",
             "TZ": "UTC", "CARGO_BUILD_JOBS": "1", "CARGO_NET_OFFLINE": "true", "CARGO_INCREMENTAL": "0",
             "CARGO_TARGET_DIR": str(child), "RUSTUP_TOOLCHAIN": VERSION, "RUSTC": str(TOOL_BIN / "rustc"),
             "RUST_TEST_THREADS": "1", "RAYON_NUM_THREADS": "1"}, unknown)


def reject_configs():
    candidates = [parent / ".cargo" / name for parent in (REPO, *REPO.parents) for name in ("config", "config.toml")]
    candidates.extend(HOME / ".cargo" / name for name in ("config", "config.toml"))
    candidates.extend(parent / name for parent in (REPO, *REPO.parents) for name in ("rust-toolchain", "rust-toolchain.toml"))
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
    return [str(cargo), "check", "--workspace", "--all-targets", "--target", HOST, "--locked", "--offline", "-j1",
            "--message-format=json", "-vv"]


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


from . import msrv_capture_source_plan as _source_plan
from . import msrv_capture_sources as _sources

def source_observations(units):
    return _sources.source_observations(units)


def _source_inventory(root):
    return _sources.source_inventory(root)


def checksum_observation(root):
    return _sources.checksum_observation(root)


def registry_inventory(root, archive, checksum):
    return _sources.registry_inventory(root, archive, checksum)


def git_inventory(root, frozen):
    return _source_plan.git_inventory(root, frozen)


def plan_source_observations(plan, frozen, *, frame=None):
    return _source_plan.plan_source_observations(plan, frozen, frame=frame)
