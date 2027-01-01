"""MSRV 検査のテスト単位、補助ビルドとチェックサムの入力を用意する。"""

from copy import deepcopy
import io
import json
from pathlib import Path
import tarfile

from ..test_msrv_verifier import E, G, P


def checksum_state(f, source, present=True):
    file = source / ".cargo-checksum.json"
    state = {"state": "present", "sha256": E.sha(file)} if present else {"state": "absent"}
    f.capture["checksum_observations"][str(file)] = {"before": state, "after": deepcopy(state)}


def add_test(f, consumer=False):
    normal = f.plan["consumer"] if consumer else f.plan["units"][0]
    unit = {**deepcopy(normal), "test": True}
    if consumer:
        unit.update(workspace_root=normal["workspace_root"], source_seal_sha256=f.binding["source_seal_sha256"])
    f.plan["ancillary_catalog"].append(unit)
    out = f.child / "test-output"
    out.mkdir()
    crate = unit["target"]["name"].replace("-", "_")
    binary = out / (crate + "-test")
    binary.write_bytes(b"synthetic test output; never executed")
    f.capture["files_after"][str(binary)] = E.sha(binary)
    f.artifacts.append({"reason": "compiler-artifact", "package_id": unit["package_id"], "target": deepcopy(unit["target"]),
                        "features": unit["features"][:], "profile": {"test": True}, "fresh": False,
                        "filenames": [str(binary)], "executable": str(binary)})
    args = [f.capture["toolchain"]["rustc"]["path"], "--crate-name", crate, unit["target"]["src_path"],
            "--test", "--emit=dep-info,link", "-C", "extra-filename=-test", "--out-dir", str(out)]
    for feature in unit["features"]:
        args += ["--cfg", f'feature="{feature}"']
    if unit["context"] == "target":
        args += ["--target", P.NATIVE]
    f.invocations.append(({}, args))
    return unit


def add_ancillary(f, local=False):
    source = (Path(f.plan["consumer"]["workspace_root"]) / "tools/extra-lib" if local
              else f.root / "registry/extra-lib-2.0.0")
    files = {"Cargo.toml": b'[package]\nname="extra-lib"\nversion="2.0.0"\n',
             "src/lib.rs": b"pub fn ancillary() {}\n", "build.rs": b"fn main() {}\n"}
    inventory = {}
    for name, data in files.items():
        file = source / name
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_bytes(data)
        inventory[name] = E.sha(file)
    if local:
        pid = "path+" + source.as_uri() + "#extra-lib@2.0.0"
        identity = {"source": None, "workspace_root": f.plan["consumer"]["workspace_root"],
                    "source_seal_sha256": f.binding["source_seal_sha256"]}
    else:
        archive = f.root / "extra-lib.crate"
        with tarfile.open(archive, "w") as stream:
            for name, data in files.items():
                member = tarfile.TarInfo("extra-lib-2.0.0/" + name)
                member.size = len(data)
                stream.addfile(member, io.BytesIO(data))
        checksum = E.sha(archive)
        pid = E.REGISTRY + "#extra-lib@2.0.0"
        identity = {"source": E.REGISTRY, "checksum": checksum}
        f.capture["files_before"][str(archive)] = checksum
        f.capture["files_after"][str(archive)] = checksum
        (source / ".cargo-checksum.json").write_text(json.dumps({"package": checksum, "files": inventory}))
        checksum_state(f, source)
        for phase in ("files_before", "files_after"):
            f.capture[phase][str(source / ".cargo-checksum.json")] = E.sha(source / ".cargo-checksum.json")
    for name in files:
        for phase in ("files_before", "files_after"):
            f.capture[phase][str(source / name)] = inventory[name]
    targets = [{"name": "extra_lib", "kind": ["lib"], "crate_types": ["lib"], "src_path": str(source / "src/lib.rs")},
               {"name": "build-script-build", "kind": ["custom-build"], "crate_types": ["bin"], "src_path": str(source / "build.rs")}]
    common = {"package_id": pid, "name": "extra-lib", "version": "2.0.0", "manifest_path": str(source / "Cargo.toml"),
              "metadata_rust_version": None, "features": ["extra"], "test": False, **identity}
    units = [{**deepcopy(common), "target": t, "context": "host" if i else "target"} for i, t in enumerate(targets)]
    f.plan["ancillary_catalog"].extend(units)
    descriptor = {"root": str(source), "manifest_path": common["manifest_path"],
                  "targets": sorted(t["src_path"] for t in targets),
                  "checksum_file": None if local else str(source / ".cargo-checksum.json")}
    if not local:
        descriptor.update(archive={"path": str(archive), "sha256": checksum}, files=inventory)
    f.capture["ancillary_sources"][pid] = descriptor
    directory = f.child / "extra-build-output"
    directory.mkdir()
    for i, unit in enumerate(units):
        out = f.child / ("extra-compile-" + str(i))
        out.mkdir()
        crate = unit["target"]["name"].replace("-", "_")
        compiled = out / (crate + "-extra" if i else "lib" + crate + "-extra.rmeta")
        compiled.write_bytes(b"synthetic extra compiler output")
        f.capture["files_after"][str(compiled)] = E.sha(compiled)
        binary = compiled
        if i:
            binary = out / "build-script-build"
            binary.write_bytes(compiled.read_bytes())
            f.capture["files_after"][str(binary)] = E.sha(binary)
        f.artifacts.append({"reason": "compiler-artifact", "package_id": pid, "target": deepcopy(unit["target"]),
                            "features": ["extra"], "profile": {"test": False}, "fresh": False,
                            "filenames": [str(binary)], "executable": str(binary) if i else None})
        args = [f.capture["toolchain"]["rustc"]["path"], "--crate-name", crate, unit["target"]["src_path"],
                "--crate-type", "bin" if i else "lib", "--emit=dep-info,link" if i else "--emit=dep-info,metadata",
                "-C", "extra-filename=-extra", "--out-dir", str(out), "--cfg", 'feature="extra"']
        if not i:
            args += ["--target", P.NATIVE]
        f.invocations.append(({} if i else {"OUT_DIR": str(directory)}, args))
        if i:
            f.executions.append(({"CARGO_MANIFEST_DIR": str(source), "CARGO_PKG_NAME": "extra-lib", "CARGO_PKG_VERSION": "2.0.0",
                                  "HOST": P.NATIVE, "TARGET": P.NATIVE, "OUT_DIR": str(directory)}, [str(binary)]))
            f.messages.append({"reason": "build-script-executed", "package_id": pid, "out_dir": str(directory),
                               "linked_libs": [], "linked_paths": [], "cfgs": [], "env": []})
    return units


def add_git_ancillary(f):
    units = add_ancillary(f, local=True)
    old_pid = units[0]["package_id"]
    source = "git+https://example.invalid/extra-lib?rev=" + "c" * 40 + "#" + "c" * 40
    pid = source.split("#")[0] + "#extra-lib@2.0.0"
    descriptor = f.capture["ancillary_sources"].pop(old_pid)
    root = Path(descriptor["root"])
    descriptor["files"] = {str(p.relative_to(root)): E.sha(p) for p in root.rglob("*") if p.is_file()}
    frozen = {p: h for p, h in f.capture["files_before"].items() if Path(p).is_relative_to(f.plan["consumer"]["workspace_root"])}
    f.binding["source_seal_sha256"] = G.canonical_sha(frozen)
    f.plan["consumer"]["source_seal_sha256"] = f.binding["source_seal_sha256"]
    descriptor["source_seal_sha256"] = f.binding["source_seal_sha256"]
    f.capture["ancillary_sources"][pid] = descriptor
    for unit in units:
        unit.update(package_id=pid, source=source, source_seal_sha256=f.binding["source_seal_sha256"])
        del unit["workspace_root"]
    for record in f.artifacts + f.messages:
        if record["package_id"] == old_pid:
            record["package_id"] = pid
    return units
