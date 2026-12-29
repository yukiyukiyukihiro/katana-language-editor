"""Exact artifact/source/compiler/build-script joins over observed immutable files."""

from pathlib import Path

from . import evidence as E, msrv_messages as M, msrv_plan as P
from .msrv_join_observation import checksum_observation as checksum_observation
from .msrv_join_observation import digest as digest
from .msrv_join_observation import observed, path, receipt
from .msrv_join_outputs import matches, outputs, toolchain
from .msrv_join_outputs import target_identity as target_identity
from .msrv_join_sources import ancillary_sources, consumer_sources, sources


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
