"""Exact artifact/source/compiler/build-script joins over observed immutable files."""

import hashlib
from pathlib import Path, PurePosixPath
import re
import tarfile

from . import evidence as E, generation as G, msrv_messages as M, msrv_plan as P


def path(value, directory=False, within=None):
    if not isinstance(value, str) or not value.startswith("/") or str(Path(value)) != value:
        raise ValueError("path must be absolute lexical canonical")
    result = Path(value)
    if ".." in result.parts or any(p.is_symlink() for p in (result, *result.parents)):
        raise ValueError("symlink/traversal path")
    if not (result.is_dir() if directory else result.is_file()):
        raise ValueError("missing regular file/directory")
    if within is not None and not result.is_relative_to(within):
        raise ValueError("output escaped exclusive child")
    return result


def digest(value):
    if not isinstance(value, str) or not re.fullmatch(r"[0-9a-f]{64}", value):
        raise ValueError("invalid observed SHA256")
    return value


def receipt(record):
    raw = path(record["path"]).read_bytes()
    if hashlib.sha256(raw).hexdigest() != digest(record["sha256"]):
        raise ValueError("raw capture hash mismatch")
    return raw


def observed(capture, filename, before=False, child=None):
    filename = str(path(str(filename), within=child))
    checksum = E.sha(filename)
    if capture["files_after"].get(filename) != checksum:
        raise ValueError("missing/changed observed file hash")
    if before and capture["files_before"].get(filename) != checksum:
        raise ValueError("input changed/missing before hash")
    return checksum


def checksum_observation(capture, checksum_file, checksum, inventory):
    filename = str(checksum_file)
    observations = capture["checksum_observations"]
    if not isinstance(observations, dict):
        raise ValueError("missing checksum observations")
    record = observations[filename]
    if not isinstance(record, dict) or set(record) != {"before", "after"} or record["before"] != record["after"]:
        raise ValueError("checksum presence changed/missing phase")
    observation = record["after"]
    if not isinstance(observation, dict):
        raise ValueError("malformed checksum observation")
    if observation == {"state": "absent"}:
        if (any(p.is_symlink() for p in (checksum_file, *checksum_file.parents))
                or filename in capture["files_before"] or filename in capture["files_after"]):
            raise ValueError("checksum absence is symlink or observed file")
        try:
            checksum_file.lstat()
        except FileNotFoundError:
            return
        raise ValueError("checksum claimed absent but physically exists")
    if set(observation) != {"state", "sha256"} or observation["state"] != "present":
        raise ValueError("unsupported checksum observation")
    if observed(capture, checksum_file, before=True) != digest(observation["sha256"]):
        raise ValueError("checksum observation hash mismatch")
    checksums = E.read_json(checksum_file)
    if checksums != {"package": checksum, "files": inventory}:
        raise ValueError("registry extraction checksum inventory mismatch")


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


def toolchain(capture):
    tools = capture["toolchain"]
    if not isinstance(tools, dict):
        raise ValueError("toolchain must be observed object")
    for name in ("cargo", "rustc"):
        record = tools[name]
        if not isinstance(record, dict) or not isinstance(record.get("version_verbose"), str):
            raise ValueError("compiler version observation must be string")
        if observed(capture, record["path"], before=True) != digest(record["sha256"]):
            raise ValueError("compiler binary hash mismatch")
        lines = record["version_verbose"].splitlines()
        if (not lines or not re.fullmatch(name + r" 1\.95\.0 \([^()]+\)", lines[0])
                or lines.count("release: 1.95.0") != 1
                or lines.count("host: " + P.NATIVE) != 1):
            raise ValueError("compiler version/host is not exact 1.95.0")
    if (not isinstance(tools.get("host_cfg"), str) or not isinstance(tools.get("target_cfg"), str)
            or tools["host_cfg"] != tools["target_cfg"]):
        raise ValueError("host/selected cfg mismatch")
    P.native_cfg(G.cfg_facts(tools["host_cfg"]))
    expected = [tools["cargo"]["path"], "check", "--workspace", "--all-targets", "--target",
                P.NATIVE, "--locked", "--offline", "-j1", "--message-format=json", "-vv"]
    if capture["argv"] != expected:
        raise ValueError("check argv differs from fixed command")


def target_identity(value):
    return {field: value[field] for field in ("name", "kind", "crate_types", "src_path")}


def matches(u, artifact, invocation, test=False):
    options = invocation["options"]
    return (artifact["package_id"] == u["package_id"]
            and target_identity(artifact["target"]) == target_identity(u["target"])
            and artifact["features"] == u["features"] == invocation["features"]
            and options["--crate-name"] == u["target"]["name"].replace("-", "_")
            and (options.get("--crate-type") is None and test
                 or options.get("--crate-type", "").split(",") == u["target"]["crate_types"])
            and invocation["input"] == u["target"]["src_path"]
            and ("--test" in options) is test
            and artifact["profile"]["test"] is test
            and ("target" if "--target" in options else "host") == u["context"]
            and options.get("--target", P.NATIVE) == P.NATIVE)


def outputs(u, artifact, invocation, capture, child, test=False):
    out = path(invocation["options"]["--out-dir"], directory=True, within=child)
    base = invocation["options"]["--crate-name"] + invocation["suffix"]
    kinds = u["target"]["kind"]
    if kinds == ["bin"] and not test and ("metadata" not in invocation["emit"] or "link" in invocation["emit"]):
        raise ValueError("consumer needs normal check metadata output")
    filenames = artifact["filenames"]
    if not isinstance(filenames, list) or not filenames or len(set(filenames)) != len(filenames):
        raise ValueError("missing/duplicate artifact filenames")
    for file in filenames:
        observed(capture, file, child=child)
    executable = artifact["executable"]
    if executable is not None and executable not in filenames:
        raise ValueError("artifact executable absent from filenames")
    if test:
        expected = set()
        if "metadata" in invocation["emit"]:
            expected.add(str(out / ("lib" + base + ".rmeta")))
        binary = str(out / base) if "link" in invocation["emit"] else None
        if binary is not None:
            expected.add(binary)
        if not expected or set(filenames) != expected or executable != binary:
            raise ValueError("test artifact differs from exact rustc output")
        return None
    if kinds == ["custom-build"]:
        if "link" not in invocation["emit"]:
            raise ValueError("build script lacks linked binary")
        compiled = out / base
        compiled_sha = observed(capture, compiled, child=child)
        binary = executable if executable is not None else filenames[0] if len(filenames) == 1 else None
        if binary is None or len(filenames) != 1:
            raise ValueError("ambiguous build-script binary")
        binary_path = path(binary, within=child)
        if binary_path != compiled:
            if binary_path != out / "build-script-build" or E.sha(binary_path) != compiled_sha:
                raise ValueError("build-script copy directory/content mismatch")
        return str(binary_path)
    expected = set()
    if "metadata" in invocation["emit"]:
        expected.add(str(out / ("lib" + base + ".rmeta")))
    if "link" in invocation["emit"]:
        for crate_type in u["target"]["crate_types"]:
            extension = {"lib": ".rlib", "rlib": ".rlib", "proc-macro": ".dylib",
                         "dylib": ".dylib", "cdylib": ".dylib", "staticlib": ".a"}.get(crate_type)
            if extension is None:
                raise ValueError("unsupported library output kind")
            expected.add(str(out / ("lib" + base + extension)))
    if set(filenames) != expected or not expected or executable is not None:
        raise ValueError("artifact filenames differ from exact rustc outputs")
    return None


def join(plan, capture, *, frame=None):
    toolchain(capture)
    child_record = capture["child"]
    if (not isinstance(child_record, dict)
            or any(child_record.get(field) is not True for field in ("created_empty", "exclusive", "owned"))):
        raise ValueError("child not exclusively created empty/owned")
    child = path(child_record["path"], directory=True)
    cwd = path(capture["cwd"], directory=True)
    if str(cwd) != plan["consumer"]["workspace_root"]:
        raise ValueError("observed check cwd differs from frozen workspace")
    sources(plan, capture)
    consumer_sources(plan, capture)
    ancillary_sources(plan, capture, frame=frame)
    checksum_paths = {str(Path(u["manifest_path"]).parent / ".cargo-checksum.json")
                      for u in plan["units"] + plan["ancillary_catalog"] if u["source"] == E.REGISTRY}
    if not isinstance(capture.get("checksum_observations"), dict) or set(capture["checksum_observations"]) != checksum_paths:
        raise ValueError("checksum observation paths differ from catalog")
    records = M.jsonl(receipt(capture["stdout"]))
    invocations = M.running(receipt(capture["stderr"]))
    compilers, runs = [], []
    for invocation in invocations:
        if invocation["program"] == capture["toolchain"]["rustc"]["path"]:
            compiler = M.compiler(invocation)
            original = compiler["input"]
            source = Path(original)
            if not source.is_absolute():
                if ".." in source.parts:
                    raise ValueError("relative rustc source traversal")
                source = path(str(cwd / source), within=cwd)
            else:
                source = path(original)
            compiler.update(input=str(source), original_input=original, cwd=str(cwd))
            compilers.append(compiler)
        else:
            if invocation["args"]:
                raise ValueError("unsupported Running program arguments/wrapper")
            path(invocation["program"], within=child)
            runs.append(invocation)
    artifacts = [r for r in records if r["reason"] == "compiler-artifact"]
    joined, ancillary, build_units, consumer_join = [], [], [], None
    used_artifacts, used_compilers = set(), set()
    for unit in plan["units"] + [plan["consumer"]]:
        candidates = []
        for artifact in artifacts:
            for invocation in compilers:
                if not matches(unit, artifact, invocation):
                    continue
                try:
                    binary = outputs(unit, artifact, invocation, capture, child)
                except ValueError:
                    continue
                candidates.append((artifact, invocation, binary))
        if len(candidates) != 1:
            raise ValueError("missing/ambiguous exact artifact+invocation tuple")
        artifact, invocation, binary = candidates[0]
        used_artifacts.add(id(artifact))
        used_compilers.add(id(invocation))
        if artifact["fresh"] is not False or artifact["profile"]["test"] is not False:
            raise ValueError("unproven fresh cache/test unit")
        item = {"unit": unit, "invocation": invocation, "artifact": artifact,
                "compiled_at_root_msrv": "1.95.0"}
        if unit is plan["consumer"]:
            if "OUT_DIR" in invocation["env"]:
                raise ValueError("unexpected private consumer build-script context")
            consumer_join = item
        else:
            joined.append(item)
        if binary is not None:
            build_units.append((unit, binary))
    # requiredを先に確保し、残った観測だけを独立catalogへ照合する。
    for artifact in artifacts:
        if id(artifact) in used_artifacts:
            continue
        candidates = []
        for unit in plan["ancillary_catalog"]:
            for invocation in compilers:
                if not matches(unit, artifact, invocation, test=unit["test"]):
                    continue
                try:
                    binary = outputs(unit, artifact, invocation, capture, child, test=unit["test"])
                except ValueError:
                    continue
                candidates.append((unit, invocation, binary))
        if len(candidates) != 1 or artifact["fresh"] is not False:
            raise ValueError("missing/ambiguous/fresh ancillary artifact tuple")
        unit, invocation, binary = candidates[0]
        if id(invocation) in used_compilers:
            raise ValueError("ancillary artifact reused required/other invocation")
        used_artifacts.add(id(artifact))
        used_compilers.add(id(invocation))
        ancillary.append({"unit": unit, "invocation": invocation, "artifact": artifact})
        if binary is not None:
            build_units.append((unit, binary))
    if any(id(invocation) not in used_compilers for invocation in compilers):
        raise ValueError("unmatched observed rustc invocation")
    messages = [r for r in records if r["reason"] == "build-script-executed"]
    executions = []
    for run in runs:
        env = run["env"]
        matches_binary = [(u, b) for u, b in build_units if b == run["program"]
                          and env.get("CARGO_MANIFEST_DIR") == str(Path(u["manifest_path"]).parent)
                          and env.get("CARGO_PKG_NAME") == u["name"]
                          and env.get("CARGO_PKG_VERSION") == u["version"]]
        if len(matches_binary) != 1 or env.get("HOST") != P.NATIVE or env.get("TARGET") != P.NATIVE:
            raise ValueError("build-script executable/package/host/target mismatch")
        u, _ = matches_binary[0]
        observed(capture, run["program"], child=child)
        directory = str(path(env["OUT_DIR"], directory=True, within=child))
        matching_messages = [m for m in messages if m["package_id"] == u["package_id"] and m["out_dir"] == directory]
        if len(matching_messages) != 1:
            raise ValueError("missing/ambiguous build-script output message")
        message = matching_messages[0]
        for field in ("linked_libs", "linked_paths", "cfgs", "env"):
            if not isinstance(message[field], list):
                raise ValueError("invalid build-script output fields")
        consumers = [item for item in joined + ancillary if item["unit"]["package_id"] == u["package_id"]
                     and item["unit"]["target"]["kind"] != ["custom-build"]
                     and item["invocation"]["env"].get("OUT_DIR") == directory]
        contexts = {item["unit"]["context"] for item in consumers}
        if len(contexts) != 1:
            raise ValueError("build-script OUT_DIR context missing/ambiguous")
        executions.append({"package_id": u["package_id"], "context": next(iter(contexts)),
                           "out_dir": directory, "run": run, "message": message})
    keys = [(e["package_id"], e["context"], e["out_dir"]) for e in executions]
    if len(set(keys)) != len(keys):
        raise ValueError("duplicate build-script execution")
    for unit, _ in build_units:
        if not any(e["package_id"] == unit["package_id"] for e in executions):
            raise ValueError("missing build-script execution")
    for item in joined + ancillary:
        u, env = item["unit"], item["invocation"]["env"]
        if u["target"]["kind"] == ["custom-build"]:
            continue
        has_build = any(b[0]["package_id"] == u["package_id"] for b in build_units)
        matching = [e for e in executions if e["package_id"] == u["package_id"]
                    and e["context"] == u["context"] and e["out_dir"] == env.get("OUT_DIR")]
        if (has_build and len(matching) != 1) or (not has_build and "OUT_DIR" in env):
            raise ValueError("consumer OUT_DIR not joined to execution context")
    if any(not any(e["message"] is m for e in executions) for m in messages):
        raise ValueError("cached/unmatched build-script output")
    return {"units": joined, "build_outputs": executions, "consumer": consumer_join, "ancillary_units": ancillary}
