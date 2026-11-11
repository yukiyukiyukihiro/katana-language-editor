"""Finite synthetic units and real temporary files; never compiler execution proof."""

from copy import deepcopy
import hashlib
import io
import json
from pathlib import Path
import shlex
import tarfile
import tempfile
import unittest

BASE = Path(__file__).resolve().parent
REPO = BASE.parents[2]
from . import evidence as E, generation as G
from . import msrv_plan as P, msrv_messages as M, msrv_state as S
from .prefixedsupport.msrv_fixtures import RESOURCES, load_saved_graph, runtime_directory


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


class VerifierTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(dir=runtime_directory(REPO))
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.f = CaptureFixture(self.root)

    def rejected(self, state="pending"):
        result = self.f.verify()
        self.assertEqual(result["state"], state, result)
        self.assertEqual(result["exit_code"], 1)
        self.assertEqual(result["units"], [])
        self.assertTrue(result["errors"])

    def test_normal_synthetic_join_does_not_rewrite_raw(self):
        before = deepcopy(self.f.audit)
        raw_bytes = Path(self.f.raw["report"]["path"]).read_bytes()
        result = self.f.verify()
        self.assertEqual(result["state"], "accepted", result)
        self.assertEqual(result["audit"], before)
        self.assertEqual(Path(self.f.raw["report"]["path"]).read_bytes(), raw_bytes)
        self.assertEqual(result["units"][0]["compiled_at_root_msrv"], "1.95.0")
        self.assertEqual(result["consumer"]["unit"], self.f.plan["consumer"])
        self.assertEqual(len(self.f.capture["sources"]), 1)

    def test_no_capture_is_pending(self):
        result = S.verify(self.f.raw, self.f.plan, None, self.f.binding)
        self.assertEqual(result["state"], "pending")

    def test_raw_pass_has_no_compile_claim(self):
        self.f.plan["units"][0]["metadata_rust_version"] = "1.95.0"
        self.f.plan["unknown_msrv"] = []
        self.f.audit.update(status="pass", ok=True, unknown_msrv=[])
        self.f.raw["exit_code"] = 0
        self.f.save_audit()
        result = self.f.verify()
        self.assertEqual(result["state"], "accepted", result)
        self.assertEqual(result["units"], [])

    def test_raw_ordinary_error_cannot_be_rescued(self):
        self.f.audit["errors"] = ["ordinary error"]
        self.f.save_audit()
        self.rejected("failed")

    def test_raw_partial_failure_cannot_be_rescued(self):
        self.f.raw["completed"] = False
        self.rejected("failed")

    def test_raw_unknown_empty_exit1_is_not_permitted(self):
        self.f.audit["unknown_msrv"] = []
        self.f.save_audit()
        self.rejected("failed")

    def test_raw_exit2_cannot_be_rescued(self):
        self.f.raw["exit_code"] = 2
        self.rejected("failed")

    def test_raw_boolean_false_is_not_integer_exit(self):
        self.f.raw["exit_code"] = False
        self.rejected("failed")

    def test_check_boolean_false_is_not_integer_exit(self):
        self.f.capture["exit_code"] = False
        self.rejected()

    def test_nonmetadata_unknown_is_not_rescued(self):
        self.f.audit["unknown_msrv"] = ["sample-lib:sparse"]
        self.f.save_audit()
        self.rejected("failed")

    def test_known_msrv_violation_is_not_rescued(self):
        self.f.plan["units"][0]["metadata_rust_version"] = "1.95.1"
        self.rejected("failed")

    def test_changed_run_is_pending(self):
        self.f.capture["binding"] = {**self.f.binding, "run_id": "other"}
        self.rejected()

    def test_raw_wrong_run_is_failed(self):
        self.f.raw["binding"] = {**self.f.binding, "run_id": "other"}
        self.rejected("failed")

    def test_wrong_plan_hash_is_pending(self):
        self.f.capture["plan_sha256"] = "f" * 64
        result = S.verify(self.f.raw, self.f.plan, self.f.capture, self.f.binding)
        self.assertEqual(result["state"], "pending")

    def test_check_nonzero_even_success_message(self):
        self.f.capture["exit_code"] = 101
        self.rejected()

    def test_fresh_cache_is_not_evidence(self):
        self.f.artifacts[0]["fresh"] = True
        self.f.save_check()
        self.rejected()

    def test_wrong_identity(self):
        self.f.artifacts[0]["package_id"] = E.REGISTRY + "#sample-lib@2.0.0"
        self.f.save_check()
        self.rejected()

    def test_wrong_source_identity(self):
        self.f.plan["units"][0]["source"] = "git+https://example.invalid/sample"
        self.rejected("failed")

    def test_wrong_target_source(self):
        self.f.artifacts[0]["target"] = {**self.f.artifacts[0]["target"], "src_path": str(self.root / "copied.rs")}
        self.f.save_check()
        self.rejected()

    def test_wrong_features(self):
        self.f.artifacts[0]["features"] = ["alpha"]
        self.f.save_check()
        self.rejected()

    def test_split_feature_union_not_joined(self):
        artifact = self.f.artifacts[0]
        self.f.artifacts = [{**artifact, "features": ["alpha"]}, {**artifact, "features": ["beta"]}]
        self.f.save_check()
        self.rejected()

    def test_host_cannot_satisfy_target(self):
        env, argv = self.f.invocations[0]
        self.f.invocations[0] = (env, argv[:-2])
        self.f.save_check()
        self.rejected()

    def test_test_artifact_cannot_satisfy_library(self):
        self.f.artifacts[0]["profile"]["test"] = True
        self.f.save_check()
        self.rejected()

    def test_duplicate_artifact_is_ambiguous(self):
        self.f.artifacts.append(deepcopy(self.f.artifacts[0]))
        self.f.save_check()
        self.rejected()

    def test_duplicate_invocation_is_ambiguous(self):
        self.f.invocations.append(deepcopy(self.f.invocations[0]))
        self.f.save_check()
        self.rejected()

    def test_json_duplicate_rejected(self):
        self.f.save_check(stdout=b'{"reason":"build-finished","success":false,"success":true}\n')
        self.rejected()

    def test_json_nonfinite_rejected(self):
        self.f.save_check(stdout=b'{"reason":"build-finished","success":true,"n":NaN}\n')
        self.rejected()

    def test_malformed_artifact_target_is_pending_not_exception(self):
        self.f.artifacts[0]["target"] = []
        self.f.save_check()
        self.rejected()

    def test_malformed_capture_is_pending_not_exception(self):
        result = S.verify(self.f.raw, self.f.plan, [], self.f.binding)
        self.assertEqual(result["state"], "pending")

    def test_compiler_error_even_exit0_is_pending(self):
        self.f.messages.append({"reason": "compiler-message", "message": {"level": "error"}})
        self.f.save_check()
        self.rejected()

    def test_raw_json_duplicate_is_failed(self):
        self.f.raw["report"] = self.f.write("audit.json", b'{"schema":"bad","schema":"kle-sdk-audit-result-v1"}')
        self.rejected("failed")

    def test_missing_required_output_is_pending(self):
        file = Path(self.f.artifacts[0]["filenames"][0])
        file.rename(file.with_suffix(".gone"))
        self.rejected()

    def test_extracted_source_inventory_cannot_omit_file(self):
        self.f.capture["sources"][self.f.pid]["files"].pop("src/lib.rs")
        self.rejected()

    def test_duplicate_plan_unit_is_failed(self):
        self.f.plan["units"].append(deepcopy(self.f.plan["units"][0]))
        self.rejected("failed")

    def test_json_exponent_overflow_is_pending(self):
        self.f.save_check(stdout=b'{"reason":"build-finished","success":true,"n":1e999}\n')
        self.rejected()

    def test_nonfinite_capture_field_is_pending(self):
        self.f.capture["other"] = float("inf")
        self.rejected()

    def test_conflicting_native_cfg_is_pending(self):
        toolchain = self.f.capture["toolchain"]
        toolchain["host_cfg"] += 'target_os="linux"\n'
        toolchain["target_cfg"] = toolchain["host_cfg"]
        self.rejected()

    def test_malformed_child_is_pending(self):
        self.f.capture["child"] = []
        self.rejected()

    def test_producer_observation_errors_are_pending(self):
        self.f.capture["observation_errors"] = ["missing source preflight"]
        self.rejected()

    def test_raw_report_contract_mismatch_is_failed(self):
        self.f.audit["contract_id"] = "other"
        self.f.save_audit()
        self.rejected("failed")

    def test_postflight_bound_freeze_changed_is_pending(self):
        self.f.capture["binding"] = {**self.f.binding, "freeze_sha256": "e" * 64}
        self.rejected()

    def test_unknown_running_program_is_pending(self):
        self.f.executions.append(({}, [str(self.root / "unknown")]))
        self.f.save_check()
        self.rejected()

    def test_consumer_not_selected_is_failed(self):
        self.f.plan["consumer"]["workspace_members"] = []
        self.rejected("failed")

    def test_consumer_normal_artifact_missing_is_pending(self):
        self.f.artifacts.pop()
        self.f.save_check()
        self.rejected()

    def test_consumer_normal_invocation_missing_is_pending(self):
        self.f.invocations.pop()
        self.f.save_check()
        self.rejected()

    def test_consumer_test_only_cannot_substitute(self):
        self.f.artifacts[-1]["profile"]["test"] = True
        self.f.invocations[-1][1].append("--test")
        self.f.save_check()
        self.rejected()

    def test_consumer_wrong_source_is_pending(self):
        self.f.artifacts[-1]["target"]["src_path"] = str(self.root / "other-main.rs")
        self.f.save_check()
        self.rejected()

    def test_consumer_wrong_features_is_pending(self):
        self.f.artifacts[-1]["features"] = []
        self.f.save_check()
        self.rejected()

    def test_consumer_rustc_wrong_features_is_pending(self):
        argv = self.f.invocations[-1][1]
        argv[argv.index("--cfg") + 1] = 'feature="other"'
        self.f.save_check()
        self.rejected()

    def test_consumer_local_source_preflight_required(self):
        self.f.capture["files_before"].pop(self.f.plan["consumer"]["target"]["src_path"])
        self.rejected()

    def test_consumer_root_manifest_preflight_required(self):
        self.f.capture["files_before"].pop(self.f.plan["consumer"]["root_manifest_path"])
        self.rejected()

    def test_consumer_manifest_preflight_required(self):
        self.f.capture["files_before"].pop(self.f.plan["consumer"]["manifest_path"])
        self.rejected()

    def test_consumer_local_source_changed_is_pending(self):
        file = Path(self.f.plan["consumer"]["target"]["src_path"])
        file.write_bytes(b"changed local source")
        self.f.capture["files_after"][str(file)] = E.sha(file)
        self.rejected()

    def test_consumer_source_seal_mismatch_is_failed(self):
        self.f.plan["consumer"]["source_seal_sha256"] = "f" * 64
        self.rejected("failed")

    def test_consumer_registry_archive_not_permitted(self):
        self.f.plan["consumer"]["archive"] = {}
        self.rejected("failed")

    def test_nonfinal_build_finished_rejected(self):
        raw = Path(self.f.capture["stdout"]["path"]).read_bytes()
        self.f.save_check(stdout=raw + json.dumps(self.f.artifacts[0]).encode() + b"\n")
        self.rejected()

    def test_truncated_jsonl_rejected(self):
        raw = Path(self.f.capture["stdout"]["path"]).read_bytes()
        self.f.save_check(stdout=raw.rstrip(b"\n"))
        self.rejected()

    def test_raw_hash_mutation_rejected(self):
        Path(self.f.raw["stdout"]["path"]).write_bytes(b"changed")
        self.rejected("failed")

    def test_capture_hash_mutation_rejected(self):
        Path(self.f.capture["stdout"]["path"]).write_bytes(b"changed")
        self.rejected()

    def test_output_replacement_rejected(self):
        Path(self.f.artifacts[0]["filenames"][0]).write_bytes(b"changed")
        self.rejected()

    def test_same_basename_elsewhere_not_output_join(self):
        original = Path(self.f.artifacts[0]["filenames"][0])
        other = self.f.child / "other"
        other.mkdir()
        copied = other / original.name
        copied.write_bytes(original.read_bytes())
        self.f.capture["files_after"][str(copied)] = E.sha(copied)
        self.f.artifacts[0]["filenames"] = [str(copied)]
        self.f.save_check()
        self.rejected()

    def test_source_mutation_even_resealed_after_is_rejected(self):
        file = Path(self.f.plan["units"][0]["target"]["src_path"])
        file.write_bytes(b"changed source")
        self.f.capture["files_after"][str(file)] = E.sha(file)
        self.rejected()

    def test_archive_checksum_replacement_rejected(self):
        archive = self.f.capture["sources"][self.f.pid]["archive"]
        Path(archive["path"]).write_bytes(b"replaced")
        self.rejected()

    def test_symlink_output_rejected(self):
        file = Path(self.f.artifacts[0]["filenames"][0])
        backup = file.with_suffix(".backup")
        file.rename(backup)
        file.symlink_to(backup)
        self.rejected()

    def test_alternate_compiler_rejected(self):
        self.f.invocations[0][1][0] = str(self.root / "wrapper")
        self.f.save_check()
        self.rejected()

    def test_other_compiler_version_rejected(self):
        record = self.f.capture["toolchain"]["rustc"]
        record["version_verbose"] = record["version_verbose"].replace("1.95.0", "1.99.0")
        self.rejected()

    def test_nonempty_child_not_rescued(self):
        self.f.capture["child"]["created_empty"] = False
        self.rejected()

    def test_arbitrary_check_flag_rejected(self):
        self.f.capture["argv"].append("--ignore-rust-version")
        self.rejected()


class BuildScriptTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(dir=runtime_directory(REPO))
        self.addCleanup(self.temp.cleanup)
        self.f = CaptureFixture(Path(self.temp.name), build=True, two_contexts=True)

    def rejected(self):
        self.f.save_check()
        result = self.f.verify()
        self.assertEqual(result["state"], "pending", result)
        self.assertTrue(result["errors"])

    def test_copy_name_conversion_distinct_outdir_two_contexts(self):
        result = self.f.verify()
        self.assertEqual(result["state"], "accepted", result)
        self.assertEqual({r["context"] for r in result["build_outputs"]}, {"host", "target"})
        self.assertEqual(len(result["build_outputs"]), 2)
        self.assertTrue(all("binary" not in r["message"] for r in result["build_outputs"]))
        build = next(r for r in result["units"] if r["unit"]["target"]["kind"] == ["custom-build"])
        self.assertEqual(build["invocation"]["options"]["--crate-name"], "build_script_build")
        self.assertNotEqual(build["invocation"]["options"]["--out-dir"], result["build_outputs"][0]["out_dir"])
        artifact_file = Path(build["artifact"]["executable"])
        compiled = artifact_file.parent / "build_script_build-3"
        self.assertNotEqual(artifact_file.stat().st_ino, compiled.stat().st_ino)
        self.assertEqual(E.sha(artifact_file), E.sha(compiled))

    def test_missing_running_not_cached_success(self):
        self.f.executions.pop()
        self.rejected()

    def test_wrong_buildscript_package_env(self):
        self.f.executions[0][0]["CARGO_PKG_VERSION"] = "9.0.0"
        self.rejected()

    def test_cross_target_buildscript_env_is_pending(self):
        self.f.executions[0][0]["TARGET"] = "x86_64-unknown-linux-gnu"
        self.rejected()

    def test_missing_fourth_join_message_is_pending(self):
        self.f.messages.pop()
        self.rejected()

    def test_outdir_same_basename_elsewhere_rejected(self):
        self.f.messages[0]["out_dir"] = str(self.f.root / Path(self.f.messages[0]["out_dir"]).name)
        self.rejected()

    def test_two_contexts_must_not_share_outdir(self):
        self.f.invocations[1][0]["OUT_DIR"] = self.f.invocations[0][0]["OUT_DIR"]
        self.rejected()

    def test_copy_same_name_different_content_rejected(self):
        binary = Path(self.f.executions[0][1][0])
        binary.write_bytes(b"different copy")
        self.f.capture["files_after"][str(binary)] = E.sha(binary)
        self.rejected()

    def test_build_name_not_rustc_crate_name(self):
        self.f.invocations[2][1][2] = "build-script-build"
        self.rejected()

    def test_duplicate_buildscript_message_rejected(self):
        self.f.messages.append(deepcopy(self.f.messages[0]))
        self.rejected()

    def test_duplicate_buildscript_run_rejected(self):
        self.f.executions.append(deepcopy(self.f.executions[0]))
        self.rejected()


class ParserTests(unittest.TestCase):
    def test_shlex_does_not_execute_shell(self):
        value = M.running(b" Running `A='$(not-executed)' /bin/never-run`\n")[0]
        self.assertEqual(value["env"]["A"], "$(not-executed)")

    def test_bad_quote_and_duplicate_env(self):
        for raw in (b" Running `A='broken /bin/x`\n", b" Running `A=x A=y /bin/x`\n", b" Running `/bin/x\nmore`\n"):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                M.running(raw)

    def test_feature_quote_preserved(self):
        running = M.running(b" Running `/bin/rustc --crate-name a /src/a.rs --crate-type lib --emit=metadata --out-dir /out -C extra-filename=-1 --cfg 'feature=\"a\"'`\n")[0]
        self.assertEqual(M.compiler(running)["features"], ["a"])

    def test_duplicate_identity_option_rejected(self):
        with self.assertRaises(ValueError):
            M.compiler({"args": ["--crate-name", "a", "--crate-name", "b"], "program": "/rustc", "env": {}})


class PlanTests(unittest.TestCase):
    def fixture(self):
        source = str(runtime_directory(REPO) / "finite-unused-source")
        def package(name):
            return {"id": E.REGISTRY + "#" + name + "@1.0.0", "name": name, "version": "1.0.0", "source": E.REGISTRY,
                    "rust_version": None, "manifest_path": source + "/" + name + "/Cargo.toml", "dependencies": [], "features": {},
                    "targets": [{"name": name.replace("-", "_"), "kind": ["lib"], "crate_types": ["lib"], "src_path": source + "/" + name + "/src/lib.rs"}]}
        sdk, dep = package("sdk"), package("new-conditional")
        manifest = Path(source) / "tools/katana-parity-check/Cargo.toml"
        consumer = {**package("katana-parity-check"), "source": None, "manifest_path": str(manifest), "rust_version": "1.95.0"}
        consumer["targets"] = [{"name": "katana-parity-check", "kind": ["bin"], "crate_types": ["bin"],
                                "src_path": str(manifest.parent / "src/main.rs")}]
        consumer["id"] = "path+" + manifest.parent.as_uri() + "#katana-parity-check@1.0.0"
        def declaration(p, kind=None, target=None):
            return {"name": p["name"], "kind": kind, "target": target, "req": "=1.0.0", "optional": False,
                    "uses_default_features": False, "features": []}
        consumer["dependencies"] = [declaration(sdk)]
        sdk["dependencies"] = [declaration(dep, target='cfg(target_os = "macos")')]
        packages = [consumer, sdk, dep]
        nodes = [{"id": p["id"], "features": [], "deps": []} for p in packages]
        def edge(p, target=None, kind=None):
            return {"pkg": p["id"], "name": p["targets"][0]["name"], "dep_kinds": [{"kind": kind, "target": target}]}
        nodes[0]["deps"] = [edge(sdk)]
        nodes[1]["deps"] = [edge(dep, 'cfg(target_os = "macos")')]
        lock = {E.identity(p): {"name": p["name"], "version": "1.0.0", "source": p["source"], "checksum": "a" * 64,
                               "dependencies": [d["name"] + " 1.0.0" for d in p["dependencies"]]} for p in packages}
        binding = {field: "b" * 64 if field.endswith("sha256") else field for field in P.BINDING}
        return {"packages": packages, "resolve": {"nodes": nodes}, "workspace_root": source,
                "workspace_members": [consumer["id"]]}, lock, binding

    def test_new_conditional_identity_obligation_is_derived(self):
        metadata, lock, binding = self.fixture()
        plan = P.build(metadata, metadata, lock, {"id": "finite", "sdk": {"sdk": {}}}, P.NATIVE,
                       E.read_json(RESOURCES / "capture-fixture.json")["native_cfg"], binding)
        self.assertEqual({u["name"] for u in plan["units"]}, {"sdk", "new-conditional"})
        self.assertEqual(len(plan["unknown_msrv"]), 2)
        self.assertEqual(plan["consumer"]["package_id"], metadata["workspace_members"][0])

    def test_unselected_consumer_is_rejected_before_check(self):
        metadata, lock, binding = self.fixture()
        metadata["workspace_members"] = []
        with self.assertRaisesRegex(ValueError, "workspace member"):
            P.build(metadata, metadata, lock, {"id": "finite", "sdk": {"sdk": {}}}, P.NATIVE,
                    E.read_json(RESOURCES / "capture-fixture.json")["native_cfg"], binding)

    def test_feature_gated_consumer_bin_is_rejected(self):
        metadata, lock, binding = self.fixture()
        metadata["packages"][0]["targets"][0]["required-features"] = ["optional-gate"]
        with self.assertRaisesRegex(ValueError, "ungated"):
            P.build(metadata, metadata, lock, {"id": "finite", "sdk": {"sdk": {}}}, P.NATIVE,
                    E.read_json(RESOURCES / "capture-fixture.json")["native_cfg"], binding)

    def test_consumer_test_target_not_normal_bin(self):
        metadata, lock, binding = self.fixture()
        metadata["packages"][0]["targets"][0]["kind"] = ["test"]
        with self.assertRaisesRegex(ValueError, "normal bin"):
            P.build(metadata, metadata, lock, {"id": "finite", "sdk": {"sdk": {}}}, P.NATIVE,
                    E.read_json(RESOURCES / "capture-fixture.json")["native_cfg"], binding)

    def test_missing_conditional_edge_is_not_dropped(self):
        metadata, lock, binding = self.fixture()
        metadata["resolve"]["nodes"][1]["deps"] = []
        with self.assertRaises(ValueError):
            P.build(metadata, metadata, lock, {"id": "finite", "sdk": {"sdk": {}}}, P.NATIVE,
                    E.read_json(RESOURCES / "capture-fixture.json")["native_cfg"], binding)

    def test_build_edge_and_proc_macro_are_host(self):
        metadata, lock, binding = self.fixture()
        metadata["packages"][1]["dependencies"][0]["kind"] = "build"
        metadata["resolve"]["nodes"][1]["deps"][0]["dep_kinds"][0]["kind"] = "build"
        metadata["packages"][2]["targets"][0].update(kind=["proc-macro"], crate_types=["proc-macro"])
        plan = P.build(metadata, metadata, lock, {"id": "finite", "sdk": {"sdk": {}}}, P.NATIVE,
                       E.read_json(RESOURCES / "capture-fixture.json")["native_cfg"], binding)
        self.assertEqual(next(u for u in plan["units"] if u["name"] == "new-conditional")["context"], "host")

    def test_saved_scope_not_all467_compile_obligation(self):
        scope = E.read_json(RESOURCES / "sdk-msrv-scope-facts.json")
        self.assertEqual(len(scope["closure"]), 75)
        self.assertEqual(len(scope["unknown_msrv"]), 11)
        self.assertEqual(scope["counts"]["metadata_packages"], 467)
        self.assertEqual(len(scope["host_proc_macro_facts"]), 5)
        self.assertEqual(next(p for p in scope["closure"] if p["name"] == "smallvec")["features"],
                         ["const_generics", "const_new", "serde", "union", "write"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
