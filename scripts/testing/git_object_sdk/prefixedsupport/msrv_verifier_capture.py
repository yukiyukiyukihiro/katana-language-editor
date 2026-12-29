"""Finite synthetic units and real temporary files; never compiler execution proof."""

from copy import deepcopy
import io
import json
from pathlib import Path
import shlex
import tarfile

from .. import evidence as E, generation as G
from .. import msrv_plan as P, msrv_state as S
from .msrv_fixtures import RESOURCES


BASE = Path(__file__).resolve().parents[1]
REPO = BASE.parents[2]


class CaptureFixture:
    def __init__(self, root, build=False, two_contexts=False):
        self.root = root
        template = E.read_json(RESOURCES / "capture-fixture.json")
        self.binding = {field: "a" * 64 if field.endswith("sha256") else field for field in P.BINDING}
        source = root / "registry/sample-lib-1.0.0"
        self.pid = E.REGISTRY + "#sample-lib@1.0.0"
        files = {"Cargo.toml": b'[package]\nname="sample-lib"\nversion="1.0.0"\n', "src/lib.rs": b"pub fn unit() {}\n"}
        if build:
            files["build.rs"] = b"fn main() {}\n"
        archive = root / "archive.crate"
        with tarfile.open(archive, "w") as stream:
            for name, data in files.items():
                member = tarfile.TarInfo("sample-lib-1.0.0/" + name)
                member.size = len(data)
                stream.addfile(member, io.BytesIO(data))
        checksum = E.sha(archive)
        inventory = {}
        for name, data in files.items():
            file = source / name
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_bytes(data)
            inventory[name] = E.sha(file)
        (source / ".cargo-checksum.json").write_text(json.dumps({"package": checksum, "files": inventory}))
        target = {**template["crate_target"], "src_path": str(source / "src/lib.rs")}
        unit = {"package_id": self.pid, "name": "sample-lib", "version": "1.0.0", "source": E.REGISTRY,
                "checksum": checksum, "metadata_rust_version": None, "manifest_path": str(source / "Cargo.toml"),
                "target": target, "features": template["feature_set"], "context": "target"}
        units = [unit]
        if two_contexts:
            units.append({**deepcopy(unit), "context": "host"})
        if build:
            units.append({**deepcopy(unit), "target": {**template["build_target"], "src_path": str(source / "build.rs")}, "context": "host"})
        self.plan = {"schema": "kle-sdk-msrv-plan-v1", "binding": self.binding, "contract_id": "finite",
                     "host": P.NATIVE, "target": P.NATIVE, "units": units, "unknown_msrv": ["sample-lib@1.0.0:metadata"]}
        self.child = root / "child"
        self.child.mkdir()
        tools = {}
        for name in ("cargo", "rustc"):
            file = root / name
            file.write_bytes(b"synthetic binary bytes, never execute " + name.encode())
            tools[name] = {"path": str(file), "sha256": E.sha(file),
                           "version_verbose": f"{name} 1.95.0 (finite 2026-01-01)\nrelease: 1.95.0\nhost: {P.NATIVE}\n"}
        tools.update(host_cfg=template["native_cfg"], target_cfg=template["native_cfg"])
        self.capture = {"schema": "kle-sdk-msrv-capture-v1", "binding": self.binding,
                        "plan_sha256": G.canonical_sha(self.plan), "exit_code": 0, "completed": True,
                        "toolchain": tools, "child": {"path": str(self.child), "exclusive": True, "owned": True, "created_empty": True},
                        "sources": {self.pid: {"root": str(source), "archive": {"path": str(archive), "sha256": checksum}, "files": inventory}}}
        self.capture["argv"] = [tools["cargo"]["path"], "check", "--workspace", "--all-targets", "--target", P.NATIVE,
                                "--locked", "--offline", "-j1", "--message-format=json", "-vv"]
        inputs = [archive, *[source / name for name in files], source / ".cargo-checksum.json", root / "cargo", root / "rustc"]
        self.capture["files_before"] = {str(file): E.sha(file) for file in inputs}
        self.capture["files_after"] = dict(self.capture["files_before"])
        self.artifacts, self.invocations, self.executions, self.messages = [], [], [], []
        self.directories = {}
        if build:
            for context in ("target", "host") if two_contexts else ("target",):
                directory = self.child / (context + "-build-output")
                directory.mkdir()
                self.directories[context] = str(directory)
        for index, u in enumerate(units):
            custom = u["target"]["kind"] == ["custom-build"]
            out = self.child / ("compile-" + str(index))
            out.mkdir()
            crate_name = u["target"]["name"].replace("-", "_")
            suffix = "-" + str(index + 1)
            filename = out / (crate_name + suffix if custom else "lib" + crate_name + suffix + ".rmeta")
            filename.write_bytes(b"synthetic compiler output")
            self.capture["files_after"][str(filename)] = E.sha(filename)
            if custom:
                copied = out / "build-script-build"
                copied.write_bytes(filename.read_bytes())
                self.capture["files_after"][str(copied)] = E.sha(copied)
                binary = str(copied)
            else:
                binary = str(filename)
            artifact = {"reason": "compiler-artifact", "package_id": self.pid, "target": u["target"],
                        "features": u["features"], "filenames": [binary], "executable": binary if custom else None,
                        "profile": {"test": False}, "fresh": False}
            argv = [tools["rustc"]["path"], "--crate-name", crate_name, u["target"]["src_path"],
                    "--crate-type", ",".join(u["target"]["crate_types"]), "--edition=2021",
                    "--emit=" + ("dep-info,link" if custom else "dep-info,metadata"),
                    "-C", "extra-filename=" + suffix, "--out-dir", str(out)]
            for feature in u["features"]:
                argv += ["--cfg", f'feature="{feature}"']
            if u["context"] == "target":
                argv += ["--target", P.NATIVE]
            env = {"OUT_DIR": self.directories[u["context"]]} if build and not custom else {}
            self.artifacts.append(artifact)
            self.invocations.append((env, argv))
            if custom:
                for context, directory in self.directories.items():
                    env = {"CARGO_MANIFEST_DIR": str(source), "CARGO_PKG_NAME": "sample-lib", "CARGO_PKG_VERSION": "1.0.0",
                           "HOST": P.NATIVE, "TARGET": P.NATIVE, "OUT_DIR": directory}
                    self.executions.append((env, [binary]))
                    self.messages.append({"reason": "build-script-executed", "package_id": self.pid, "out_dir": directory,
                                          **deepcopy(template["build_outputs"])})
        workspace = root / "workspace"
        manifest = workspace / "tools/katana-parity-check/Cargo.toml"
        main = manifest.parent / "src/main.rs"
        main.parent.mkdir(parents=True)
        (workspace / "Cargo.toml").write_text('[workspace]\nmembers=["tools/katana-parity-check"]\n')
        manifest.write_text('[package]\nname="katana-parity-check"\nversion="0.1.0"\nrust-version="1.95.0"\n')
        main.write_text("fn main() {}\n")
        local_files = {str(file): E.sha(file) for file in (workspace / "Cargo.toml", manifest, main)}
        self.binding["source_seal_sha256"] = G.canonical_sha(local_files)
        consumer_id = "path+" + manifest.parent.as_uri() + "#0.1.0"
        consumer = {"package_id": consumer_id, "name": "katana-parity-check", "version": "0.1.0", "source": None,
                    "metadata_rust_version": "1.95.0", "manifest_path": str(manifest),
                    "target": {"name": "katana-parity-check", "kind": ["bin"], "crate_types": ["bin"], "src_path": str(main)},
                    "features": ["consumer-feature"], "context": "target", "workspace_root": str(workspace),
                    "workspace_members": [consumer_id], "root_manifest_path": str(workspace / "Cargo.toml"),
                    "source_seal_sha256": self.binding["source_seal_sha256"]}
        self.plan["consumer"] = consumer
        self.plan["ancillary_catalog"] = []
        self.capture["cwd"] = str(workspace)
        self.capture["ancillary_sources"] = {}
        checksum_file = str(source / ".cargo-checksum.json")
        checksum_state = {"state": "present", "sha256": E.sha(checksum_file)}
        self.capture["checksum_observations"] = {checksum_file: {"before": checksum_state, "after": deepcopy(checksum_state)}}
        self.capture["files_before"].update(local_files)
        self.capture["files_after"].update(local_files)
        consumer_out = self.child / "consumer"
        consumer_out.mkdir()
        consumer_metadata = consumer_out / "libkatana_parity_check-local.rmeta"
        consumer_metadata.write_bytes(b"synthetic consumer metadata; never compiled")
        self.capture["files_after"][str(consumer_metadata)] = E.sha(consumer_metadata)
        self.artifacts.append({"reason": "compiler-artifact", "package_id": consumer_id, "target": deepcopy(consumer["target"]),
                               "features": consumer["features"][:], "filenames": [str(consumer_metadata)], "executable": None,
                               "profile": {"test": False}, "fresh": False})
        self.invocations.append(({}, [tools["rustc"]["path"], "--crate-name", "katana_parity_check", str(main),
                                     "--crate-type", "bin", "--emit=dep-info,metadata", "-C", "extra-filename=-local",
                                     "--out-dir", str(consumer_out), "--cfg", 'feature="consumer-feature"', "--target", P.NATIVE]))
        self.capture["plan_sha256"] = G.canonical_sha(self.plan)
        self.audit = {"schema": "kle-sdk-audit-result-v1", "status": "pending", "ok": False, "errors": [],
                      "unknown_msrv": self.plan["unknown_msrv"], "contract_id": "finite", "target": P.NATIVE,
                      "input_sha256": {str(source / "Cargo.toml"): E.sha(source / "Cargo.toml")}, "scope": "synthetic unit only"}
        self.raw = {"binding": self.binding, "argv": ["python3", "-B", "-m", "scripts.testing.git_object_sdk.audit", "--frame", str(root)],
                    "exit_code": 1, "completed": True,
                    "stdout": self.write("audit.stdout", b""), "stderr": self.write("audit.stderr", b"")}
        self.save_audit()
        self.save_check()

    def write(self, name, data):
        file = self.root / name
        file.write_bytes(data)
        return {"path": str(file), "sha256": E.sha(file)}

    def save_audit(self):
        self.raw["report"] = self.write("audit.json", json.dumps(self.audit).encode())

    def save_check(self, stdout=None, stderr=None):
        records = self.artifacts + self.messages + [{"reason": "build-finished", "success": True}]
        if stdout is None:
            stdout = ("\n".join(json.dumps(record) for record in records) + "\n").encode()
        if stderr is None:
            lines = []
            for env, argv in self.invocations + self.executions:
                words = [field + "=" + value for field, value in env.items()] + argv
                lines.append("     Running `" + shlex.join(words) + "`")
            stderr = ("\n".join(lines) + "\n").encode()
        self.capture["stdout"] = self.write("check.stdout", stdout)
        self.capture["stderr"] = self.write("check.stderr", stderr)

    def verify(self):
        self.capture["plan_sha256"] = G.canonical_sha(self.plan)
        return S.verify(self.raw, self.plan, self.capture, self.binding)
