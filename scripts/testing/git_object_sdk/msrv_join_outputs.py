"""Check toolchain identity, compiler invocations and artifact outputs."""

import re

from . import evidence as E, generation as G, msrv_plan as P
from .msrv_join_observation import digest, observed, path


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
