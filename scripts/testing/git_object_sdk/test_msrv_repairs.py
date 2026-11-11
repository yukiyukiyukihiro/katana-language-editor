"""Additional synthetic positive/negative regressions; no compiler execution."""

from copy import deepcopy
import io
import json
from pathlib import Path
import tarfile
import tempfile
import unittest

from . import test_msrv_verifier as old
from .test_msrv_verifier import BASE, CaptureFixture, E, G, M, P, S
from .prefixedsupport.msrv_fixtures import load_saved_graph, runtime_directory, save_relocation_evidence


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


class RepairTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(dir=runtime_directory(old.REPO))
        self.addCleanup(self.temp.cleanup)
        self.f = CaptureFixture(Path(self.temp.name))

    def accepted(self):
        self.f.save_check()
        result = self.f.verify()
        self.assertEqual(result["state"], "accepted", result)
        self.assertEqual(len(result["units"]), len(self.f.plan["units"]))
        self.assertEqual(result["audit"]["unknown_msrv"], ["sample-lib@1.0.0:metadata"])
        self.assertTrue(all("compiled_at_root_msrv" not in u for u in result["ancillary_units"]))
        return result

    def pending(self):
        self.f.save_check()
        result = self.f.verify()
        self.assertEqual(result["state"], "pending", result)
        self.assertEqual(result["units"], [])
        self.assertTrue(result["errors"])

    def test_empty_encoded_flags_normal_cargo_positive(self):
        self.f.invocations[0][0]["CARGO_ENCODED_RUSTFLAGS"] = ""
        result = self.accepted()
        self.assertEqual(result["units"][0]["invocation"]["env"]["CARGO_ENCODED_RUSTFLAGS"], "")

    def test_nonempty_encoded_flags_negative(self):
        for value in ("--cfg injected", "\x1f", " "):
            with self.subTest(value=value):
                self.f.invocations[0][0]["CARGO_ENCODED_RUSTFLAGS"] = value
                self.pending()

    def test_empty_wrappers_and_other_flags_still_negative(self):
        for field in ("RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "RUSTFLAGS"):
            with self.subTest(field=field):
                self.f.invocations[0][0].clear()
                self.f.invocations[0][0][field] = ""
                self.pending()

    def test_relative_workspace_consumer_positive_preserves_original(self):
        args = self.f.invocations[-1][1]
        args[3] = "tools/katana-parity-check/src/main.rs"
        result = self.accepted()
        invocation = result["consumer"]["invocation"]
        self.assertEqual(invocation["original_input"], args[3])
        self.assertEqual(invocation["input"], self.f.plan["consumer"]["target"]["src_path"])
        self.assertIn(args[3], invocation["args"])

    def test_wrong_observed_cwd_negative(self):
        self.f.capture["cwd"] = str(self.f.root)
        self.pending()

    def test_missing_observed_cwd_negative(self):
        del self.f.capture["cwd"]
        self.pending()

    def test_relative_escape_and_traversal_negative(self):
        for value in ("../registry/sample-lib-1.0.0/src/lib.rs", "tools/../tools/katana-parity-check/src/main.rs"):
            with self.subTest(value=value):
                self.f.invocations[-1][1][3] = value
                self.pending()

    def test_relative_source_symlink_negative(self):
        workspace = Path(self.f.capture["cwd"])
        (workspace / "alias").symlink_to(workspace / "tools", target_is_directory=True)
        self.f.invocations[-1][1][3] = "alias/katana-parity-check/src/main.rs"
        self.pending()

    def test_multiple_relative_inputs_negative(self):
        self.f.invocations[-1][1].append("tools/katana-parity-check/src/main.rs")
        self.pending()

    def test_test_without_crate_type_positive(self):
        add_test(self.f)
        result = self.accepted()
        self.assertEqual(len(result["ancillary_units"]), 1)
        self.assertNotIn("--crate-type", result["ancillary_units"][0]["invocation"]["options"])

    def test_consumer_test_without_crate_type_positive(self):
        add_test(self.f, consumer=True)
        self.assertEqual(len(self.accepted()["ancillary_units"]), 1)

    def test_test_cannot_replace_required_normal_library(self):
        add_test(self.f)
        del self.f.artifacts[0]
        del self.f.invocations[0]
        self.pending()

    def test_test_cannot_replace_required_normal_consumer(self):
        add_test(self.f, consumer=True)
        del self.f.artifacts[1]
        del self.f.invocations[1]
        self.pending()

    def test_normal_without_crate_type_negative(self):
        args = self.f.invocations[0][1]
        index = args.index("--crate-type")
        del args[index:index + 2]
        self.pending()

    def test_uncatalogued_test_negative(self):
        add_test(self.f)
        self.f.plan["ancillary_catalog"] = []
        self.pending()

    def test_test_wrong_output_negative(self):
        add_test(self.f)
        self.f.artifacts[-1]["filenames"] = self.f.artifacts[0]["filenames"][:]
        self.pending()

    def test_non_sdk_registry_buildscript_positive(self):
        add_ancillary(self.f)
        result = self.accepted()
        self.assertEqual(len(result["ancillary_units"]), 2)
        self.assertEqual(len(result["build_outputs"]), 1)
        self.assertEqual(len(self.f.capture["sources"]), 1)

    def test_non_sdk_local_buildscript_positive(self):
        add_ancillary(self.f, local=True)
        result = self.accepted()
        self.assertEqual(len(result["ancillary_units"]), 2)

    def test_non_sdk_git_buildscript_positive(self):
        add_git_ancillary(self.f)
        self.assertEqual(len(self.accepted()["ancillary_units"]), 2)

    def test_non_sdk_git_missing_source_before_negative(self):
        units = add_git_ancillary(self.f)
        del self.f.capture["files_before"][units[0]["target"]["src_path"]]
        self.pending()

    def test_non_sdk_git_incomplete_full_inventory_negative(self):
        units = add_git_ancillary(self.f)
        descriptor = self.f.capture["ancillary_sources"][units[0]["package_id"]]
        del descriptor["files"]["build.rs"]
        self.pending()

    def test_non_sdk_git_extra_source_negative(self):
        units = add_git_ancillary(self.f)
        root = Path(units[0]["manifest_path"]).parent
        (root / "extra.rs").write_bytes(b"unexpected")
        self.pending()

    def test_non_sdk_git_source_symlink_negative(self):
        units = add_git_ancillary(self.f)
        root = Path(units[0]["manifest_path"]).parent
        (root / "alias.rs").symlink_to(root / "src/lib.rs")
        self.pending()

    def test_non_sdk_git_changed_source_even_resealed_negative(self):
        units = add_git_ancillary(self.f)
        file = Path(units[0]["target"]["src_path"])
        file.write_bytes(b"changed Git source")
        for phase in ("files_before", "files_after"):
            self.f.capture[phase][str(file)] = E.sha(file)
        self.pending()

    def test_non_sdk_git_wrong_source_seal_negative(self):
        units = add_git_ancillary(self.f)
        self.f.capture["ancillary_sources"][units[0]["package_id"]]["source_seal_sha256"] = "d" * 64
        self.pending()

    def test_ancillary_same_name_different_source_negative(self):
        add_ancillary(self.f)
        self.f.artifacts[-1]["package_id"] = "git+https://example.invalid/extra-lib#extra-lib@2.0.0"
        self.pending()

    def test_non_sdk_wrong_source_negative(self):
        add_ancillary(self.f)
        self.f.artifacts[-1]["package_id"] = E.REGISTRY + "#extra-lib@3.0.0"
        self.pending()

    def test_non_sdk_wrong_context_negative(self):
        add_ancillary(self.f)
        self.f.invocations[-1][1].extend(["--target", P.NATIVE])
        self.pending()

    def test_non_sdk_copy_wrong_hash_negative(self):
        add_ancillary(self.f)
        binary = Path(self.f.executions[-1][1][0])
        binary.write_bytes(b"wrong copy bytes")
        self.f.capture["files_after"][str(binary)] = E.sha(binary)
        self.pending()

    def test_non_sdk_wrong_outdir_negative(self):
        add_ancillary(self.f)
        self.f.messages[-1]["out_dir"] = str(self.f.child)
        self.pending()

    def test_non_sdk_wrong_execution_env_negative(self):
        add_ancillary(self.f)
        self.f.executions[-1][0]["CARGO_PKG_NAME"] = "sample-lib"
        self.pending()

    def test_non_sdk_missing_source_before_negative(self):
        units = add_ancillary(self.f)
        del self.f.capture["files_before"][units[0]["target"]["src_path"]]
        self.pending()

    def test_non_sdk_mutated_source_even_resealed_after_negative(self):
        units = add_ancillary(self.f)
        file = Path(units[0]["target"]["src_path"])
        file.write_bytes(b"mutated")
        self.f.capture["files_after"][str(file)] = E.sha(file)
        self.pending()

    def test_non_sdk_wrong_features_negative(self):
        add_ancillary(self.f)
        self.f.artifacts[-1]["features"] = []
        self.pending()

    def test_non_sdk_fresh_negative(self):
        add_ancillary(self.f)
        self.f.artifacts[-1]["fresh"] = True
        self.pending()

    def test_non_sdk_missing_run_negative(self):
        add_ancillary(self.f)
        self.f.executions.clear()
        self.pending()

    def test_non_sdk_missing_output_message_negative(self):
        add_ancillary(self.f)
        self.f.messages.clear()
        self.pending()

    def test_non_sdk_duplicate_artifact_negative(self):
        add_ancillary(self.f)
        self.f.artifacts.append(deepcopy(self.f.artifacts[-1]))
        self.pending()

    def test_non_sdk_missing_catalog_negative(self):
        add_ancillary(self.f)
        self.f.plan["ancillary_catalog"] = []
        self.pending()

    def test_unmatched_rustc_negative(self):
        args = deepcopy(self.f.invocations[0])
        args[1][3] = self.f.plan["consumer"]["target"]["src_path"]
        self.f.invocations.append(args)
        self.pending()

    def test_unmatched_build_message_negative(self):
        self.f.messages.append({"reason": "build-script-executed", "package_id": "unknown", "out_dir": str(self.f.child),
                                "linked_libs": [], "linked_paths": [], "cfgs": [], "env": []})
        self.pending()

    def test_unobserved_catalog_adds_no_compile_obligation(self):
        add_test(self.f)
        self.f.artifacts.pop()
        self.f.invocations.pop()
        self.assertEqual(self.accepted()["ancillary_units"], [])

    def test_malformed_version_verbose_is_pending(self):
        for name in ("cargo", "rustc"):
            original = self.f.capture["toolchain"][name]["version_verbose"]
            for value in (None, [], {}, 1, True):
                with self.subTest(name=name, value=value):
                    self.f.capture["toolchain"][name]["version_verbose"] = value
                    self.pending()
            self.f.capture["toolchain"][name]["version_verbose"] = original

    def test_malformed_nested_capture_is_pending(self):
        for field in ("toolchain", "child", "files_before", "files_after", "sources", "ancillary_sources", "checksum_observations"):
            original = deepcopy(self.f.capture[field])
            for value in (None, [], 1, "bad"):
                with self.subTest(field=field, value=value):
                    self.f.capture[field] = value
                    self.pending()
            self.f.capture[field] = original

    def test_malformed_toolchain_members_and_cfg_pending(self):
        for field in ("cargo", "rustc", "host_cfg", "target_cfg"):
            original = deepcopy(self.f.capture["toolchain"][field])
            for value in (None, [], {}, 7):
                with self.subTest(field=field, value=value):
                    self.f.capture["toolchain"][field] = value
                    self.pending()
            self.f.capture["toolchain"][field] = original

    def absent(self, source):
        file = source / ".cargo-checksum.json"
        file.unlink()
        for phase in ("files_before", "files_after"):
            del self.f.capture[phase][str(file)]
        checksum_state(self.f, source, present=False)
        return file

    def test_required_checksum_physical_absence_positive(self):
        source = Path(self.f.plan["units"][0]["manifest_path"]).parent
        self.absent(source)
        self.accepted()

    def test_ancillary_checksum_physical_absence_positive(self):
        units = add_ancillary(self.f)
        self.absent(Path(units[0]["manifest_path"]).parent)
        self.accepted()

    def test_checksum_absence_not_synthesized(self):
        source = Path(self.f.plan["units"][0]["manifest_path"]).parent
        file = self.absent(source)
        self.accepted()
        self.assertFalse(file.exists())
        self.assertFalse(file.is_symlink())

    def test_checksum_absent_to_present_negative(self):
        source = Path(self.f.plan["units"][0]["manifest_path"]).parent
        file = self.absent(source)
        file.write_text("{}")
        self.pending()

    def test_checksum_present_to_absent_negative(self):
        source = Path(self.f.plan["units"][0]["manifest_path"]).parent
        file = source / ".cargo-checksum.json"
        file.unlink()
        for phase in ("files_before", "files_after"):
            del self.f.capture[phase][str(file)]
        self.pending()

    def test_checksum_mismatching_beforeafter_negative(self):
        record = next(iter(self.f.capture["checksum_observations"].values()))
        record["before"] = {"state": "absent"}
        self.pending()

    def test_checksum_absence_dangling_symlink_negative(self):
        source = Path(self.f.plan["units"][0]["manifest_path"]).parent
        file = self.absent(source)
        file.symlink_to(source / "does-not-exist")
        self.pending()

    def test_checksum_present_malformed_and_mismatch_negative(self):
        source = Path(self.f.plan["units"][0]["manifest_path"]).parent
        file = source / ".cargo-checksum.json"
        for raw in (b"null", b"[]", b"{}", b'{"package":"wrong","files":{}}', b'{"x":1,"x":2}'):
            with self.subTest(raw=raw):
                file.write_bytes(raw)
                for phase in ("files_before", "files_after"):
                    self.f.capture[phase][str(file)] = E.sha(file)
                checksum_state(self.f, source)
                self.pending()

    def test_checksum_observation_malformed_negative(self):
        key = next(iter(self.f.capture["checksum_observations"]))
        for value in (None, [], {}, {"before": {"state": "absent"}},
                      {"before": {"state": "absent", "sha256": "a" * 64}, "after": {"state": "absent", "sha256": "a" * 64}}):
            with self.subTest(value=value):
                self.f.capture["checksum_observations"][key] = value
                self.pending()

    def test_checksum_missing_observation_negative(self):
        self.f.capture["checksum_observations"] = {}
        self.pending()

    def test_checksum_extra_observation_negative(self):
        self.f.capture["checksum_observations"][str(self.f.root / "extra")] = {"before": {"state": "absent"}, "after": {"state": "absent"}}
        self.pending()

    def test_absent_checksum_still_requires_archive_and_all_source_hashes(self):
        source = Path(self.f.plan["units"][0]["manifest_path"]).parent
        self.absent(source)
        file = source / "src/lib.rs"
        file.write_bytes(b"mutated archive source")
        for phase in ("files_before", "files_after"):
            self.f.capture[phase][str(file)] = E.sha(file)
        self.pending()

    def test_ancillary_absent_checksum_still_requires_full_archive(self):
        units = add_ancillary(self.f)
        source = Path(units[0]["manifest_path"]).parent
        self.absent(source)
        file = source / "extra-unpublished.rs"
        file.write_bytes(b"extra source")
        for phase in ("files_before", "files_after"):
            self.f.capture[phase][str(file)] = E.sha(file)
        self.pending()


class CatalogDerivationTests(unittest.TestCase):
    def test_real_saved_graph_required75_none11_unchanged(self):
        runtime = runtime_directory(old.REPO)
        saved = load_saved_graph(old.REPO, runtime)
        evidence = save_relocation_evidence(saved, runtime)
        self.assertTrue(evidence.is_file())
        inputs = [old.RESOURCES / name for name in ("metadata.json", "metadata-full.json", "after.toml", "target-cfg.txt")]
        before = {str(p): E.sha(p) for p in inputs}
        from . import contract
        binding = {field: "b" * 64 if field.endswith("sha256") else field for field in P.BINDING}
        plan = P.build(saved["metadata_full"], saved["metadata"], saved["lock"],
                       contract.load_contract(), P.NATIVE, saved["target_cfg"], binding)
        self.assertEqual(len({u["package_id"] for u in plan["units"]}), 75)
        self.assertEqual(len(plan["unknown_msrv"]), 11)
        self.assertEqual(next(u for u in plan["units"] if u["name"] == "smallvec")["features"],
                         ["const_generics", "const_new", "serde", "union", "write"])
        self.assertEqual(len({u["package_id"] for u in plan["units"] if "proc-macro" in u["target"]["kind"]}), 5)
        self.assertTrue(any(u["target"]["kind"] == ["custom-build"] and u["package_id"] not in
                            {r["package_id"] for r in plan["units"]} for u in plan["ancillary_catalog"]))
        self.assertTrue(all(not u["test"] for u in plan["ancillary_catalog"]
                            if u["package_id"] not in plan["consumer"]["workspace_members"]))
        self.assertEqual(before, {str(p): E.sha(p) for p in inputs})
        self.assertTrue(saved["reverse_equal"])
        self.assertEqual({item.split("#", 1)[1] for item in saved["workspace_local_ids_before"]},
                         {item.split("#", 1)[1] for item in saved["workspace_local_ids_after"]})

    def test_saved_graph_catalog_separate_from_required(self):
        metadata, lock, binding = old.PlanTests().fixture()
        plan = P.build(metadata, metadata, lock, {"id": "finite", "sdk": {"sdk": {}}}, P.NATIVE,
                       E.read_json(old.RESOURCES / "capture-fixture.json")["native_cfg"], binding)
        self.assertEqual({u["name"] for u in plan["units"]}, {"sdk", "new-conditional"})
        self.assertEqual(len(plan["unknown_msrv"]), 2)
        self.assertTrue(any(u["name"] == "katana-parity-check" and u["test"] for u in plan["ancillary_catalog"]))
        self.assertTrue(all("test" not in u for u in plan["units"]))
        changed = deepcopy(plan)
        changed["ancillary_catalog"].pop()
        self.assertNotEqual(G.canonical_sha(plan), G.canonical_sha(changed))
