"""Disk-backed synthetic audit units; not SDK IT/E2E or real controller proof."""

import copy
import json
import os
from pathlib import Path
import shutil
import tempfile
import unittest

from . import audit as A, contract as C, evidence as E, generation as G
from .prefixedsupport.normal_entry_fixtures import authenticated_manifest17
from .prefixedsupport.msrv_fixtures import runtime_directory


def lock_text(packages):
    text = "version = 4\n"
    for package in packages:
        text += "\n[[package]]\n"
        text += "".join(f"{key} = {json.dumps(value)}\n" for key, value in package.items())
    return text


class FixedSdkAuditTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="fixed-sdk-audit-", dir=runtime_directory(A.ROOT))
        self.addCleanup(self.temp.cleanup)
        self.work = Path(self.temp.name)
        self.root = self.work / "root"
        self.frame = self.root / G.FRESH_CONTROLLER_RELATIVE / "frame"
        self.frame.mkdir(parents=True)
        self.data = C.load_contract()
        package = A.ROOT / "scripts/testing/git_object_sdk"
        target = self.root / "scripts/testing/git_object_sdk"
        def copy_file(source, destination):
            if str(source).endswith(".crate"):
                os.link(source, destination)
            else:
                shutil.copyfile(source, destination)
            return destination
        shutil.copytree(package, target, copy_function=copy_file)
        for relative, raw in authenticated_manifest17().items():
            destination = self.root / relative
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes(raw)
        (self.frame / "controller").mkdir()
        for name in A.CONTROLLERS:
            (self.frame / "controller" / name).write_text("synthetic unit only; never executed\n")
        pinned = {**self.data["sdk"], **self.data["runtime"]}
        versions = {name: item["version"] for name, item in pinned.items()}
        for item in pinned.values():
            for name, requirement in item["normal_requirements"].items():
                proposed = requirement.removeprefix("^")
                if proposed.count(".") == 1:
                    proposed += ".0"
                if name not in pinned and (name not in versions or E.version(proposed) > E.version(versions[name])):
                    versions[name] = proposed
        root_manifest = E.tomllib.loads((self.root / "tools/katana-parity-check/Cargo.toml").read_text())
        self.root_names = list(root_manifest["dependencies"])
        root_defaults = {"flate2": "1.1.10", "renamore": "0.3.2", "serde": "1.0.228", "serde_json": "1.0.149",
                         "proc-macro2": "1.0.106", "sha2": "0.11.0", "syn": "3.0.0", "tar": "0.4.46", "toml": "1.1.0"}
        versions.update({name: root_defaults[name] for name in self.root_names if name not in pinned})
        versions.update({name: ver for name, ver in self.data["protected_parent_versions"].items() if name != "toml"})
        versions.update({"egui": "0.36.2", "katana-markdown-linter": "0.19.5"})
        versions[self.data["backend"]["name"]] = self.data["backend"]["version"]
        specs = [(name, ver, E.REGISTRY) for name, ver in versions.items()]
        specs.append(("toml", "0.8.2", E.REGISTRY))
        specs.append(("katana-parity-check", "0.1.0", None))
        specs.extend((f"unit-only-{index}", "1.0.0", E.REGISTRY) for index in range(724 - len(specs)))
        self.after, self.metadata = [], {"packages": [], "resolve": {"nodes": []}, "workspace_root": str(self.root.resolve()),
                                        "target_directory": str(self.work / "unused-target")}
        self.names = {name: (name, ver, source) for name, ver, source in specs if not (name == "toml" and ver == "0.8.2")}
        for name, ver, source in specs:
            checksum = pinned[name]["checksum"] if name in pinned else self.data["backend"]["checksum"] if name == "zlib-rs" else "a" * 64
            record = {"name": name, "version": ver}
            if source:
                record.update(source=source, checksum=checksum)
            self.after.append(record)
            manifest_path = (self.root / "tools/katana-parity-check/Cargo.toml" if source is None
                             else self.work / "registry" / f"{name}-{ver}" / "Cargo.toml")
            pid = (f"{source}#{name}@{ver}" if source else f"path+{manifest_path.parent.as_uri()}#{name}@{ver}")
            package = {"id": pid, "name": name, "version": ver, "source": source, "manifest_path": str(manifest_path),
                       "rust_version": "1.88", "dependencies": [], "features": {},
                       "targets": [{"name": name.replace("-", "_"), "kind": ["lib"], "crate_types": ["lib"]}]}
            features = ["sha1"] if name in pinned and name != "gix-zlib" else []
            if name == "zlib-rs":
                features = self.data["backend"]["required_features"][:]
            package["features"] = {feature: [] for feature in self.data["allowed_features"].get(name, features)}
            self.metadata["packages"].append(package)
            self.metadata["resolve"]["nodes"].append({"id": pid, "features": features, "deps": []})
        for package in self.metadata["packages"]:
            name = package["name"]
            requirements = pinned[name]["normal_requirements"] if name in pinned else {}
            if name == "katana-parity-check":
                requirements = {dep: "=" + versions[dep] if dep in self.data["sdk"] else "^" + versions[dep] for dep in self.root_names}
            for dep, requirement in requirements.items():
                destination = self.package(dep)
                package["dependencies"].append({"name": dep, "req": requirement, "kind": None, "optional": False, "target": None,
                                                "uses_default_features": False, "features": ["sha1"] if dep in self.data["sdk"] else []})
                self.node(name)["deps"].append({"name": dep.replace("-", "_"), "pkg": destination["id"],
                                               "dep_kinds": [{"kind": None, "target": None}]})
            if requirements:
                record = next(item for item in self.after if E.identity(item) == E.identity(package))
                record["dependencies"] = [f"{dep} {self.package(dep)['version']}" for dep in requirements]
        self.before = copy.deepcopy(self.after)
        old_versions = {name: item["version"] for name, item in self.data["before_sdk"].items()}
        for record in self.before:
            if record["name"] in pinned:
                name = record["name"]
                record["version"] = old_versions[name]
                archive = C.DATA_DIR / "evidence" / f"{name}-{old_versions[name]}.crate"
                record["checksum"] = E.sha(archive)
            if "dependencies" in record:
                record["dependencies"] = [f"{dep.split()[0]} {old_versions.get(dep.split()[0], dep.split()[1])}" for dep in record["dependencies"]]
        self.seal()

    def package(self, name):
        return next(p for p in self.metadata["packages"] if p["name"] == name and not (name == "toml" and p["version"] == "0.8.2"))

    def node(self, name):
        pid = self.package(name)["id"]
        return next(n for n in self.metadata["resolve"]["nodes"] if n["id"] == pid)

    def seal(self):
        (self.frame / "before.toml").write_text(lock_text(self.before))
        (self.frame / "after.toml").write_text(lock_text(self.after))
        (self.frame / "metadata.json").write_text(json.dumps(self.metadata))
        (self.frame / "metadata-full.json").write_text(json.dumps(self.metadata))
        baseline = {"schema": "kle-sdk-baseline-v1", "frame_id": "unit-frame", "baseline_id": self.data["baseline_id"],
                    "observation_kind": "parent_assistant_tool_observation", "package_count": len(self.before),
                    "root_manifest_sha256": self.data["manifest17_after"]["Cargo.toml"], "lock_sha256": E.sha(self.frame / "before.toml")}
        generation = {"schema": G.SCHEMA, "frame_id": "unit-frame", "cwd": str(self.root.resolve()),
                      "target": self.data["targets"][0], "command": ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", self.data["targets"][0]],
                      "toolchain": "1.99.1", "exit_code": 0, "locked": True, "before_sha256": E.sha(self.frame / "before.toml"),
                      "after_sha256": E.sha(self.frame / "after.toml"), "metadata_sha256": E.sha(self.frame / "metadata.json"),
                      "contract_sha256": C.EXPECTED_SHA256, "source17_sha256": A.canonical_sha(self.data["manifest17_after"])}
        freeze = {"schema": "kle-sdk-freeze-v1", "frame_id": "unit-frame", "source17": self.data["manifest17_after"],
                  "source_files": A.required_sources(self.root, self.data),
                  "controller_files": {"controller/" + name: E.sha(self.frame / "controller" / name) for name in A.CONTROLLERS}}
        selection = {"frame_id": "unit-frame", "target": self.data["targets"][0], "selection": "adopted",
                     "observation_kind": "parent_assistant_tool_observation"}
        for name, value in [("freeze.json", freeze), ("sdk-pin-selection.json", selection)]:
            (self.frame / name).write_text(json.dumps(value))
        generation.update(run_id="a" * 32, freeze_sha256=E.sha(self.frame / "freeze.json"),
                          selection_sha256=E.sha(self.frame / "sdk-pin-selection.json"))
        common = {key: value for key, value in generation.items()
                  if key not in ("schema", "command", "exit_code", "metadata_sha256")}
        facts = 'target_arch="aarch64"\ntarget_os="macos"\ntarget_env=""\ntarget_vendor="apple"\ntarget_endian="little"\ntarget_pointer_width="64"\ntarget_family="unix"\nunix\n'
        (self.frame / G.CFG_OUTPUT).write_text(facts)
        context = {"environment": {}, "cargo_config_files": {}, "operational": G.operational_environment(self.root, self.frame)}
        (self.frame / G.CONTEXT_OUTPUT).write_text(json.dumps(G.bind_context(context, G.context_binding(common, self.frame))))
        common.update(cfg_sha256=E.sha(self.frame / G.CFG_OUTPUT), context_sha256=E.sha(self.frame / G.CONTEXT_OUTPUT))
        generation.update(cfg_sha256=common["cfg_sha256"], context_sha256=common["context_sha256"])
        generation["cfg"] = {**common, "command": G.cfg_command(generation["target"]), "output": G.CFG_OUTPUT, "exit_code": 0}
        generation["graphs"] = {role: {**common, "role": role, "output": filename,
                                      "command": G.commands(generation["target"])[role], "exit_code": 0,
                                      "metadata_sha256": E.sha(self.frame / filename)}
                               for role, filename in G.OUTPUTS.items()}
        for name, value in [("baseline.json", baseline), ("generation.json", generation)]:
            (self.frame / name).write_text(json.dumps(value))

    def change_json(self, name, update):
        path = self.frame / name
        value = E.read_json(path)
        update(value)
        path.write_text(json.dumps(value))

    def reseal_cfg_target(self, receipt):
        fixtures = {
            "aarch64-apple-darwin": ('aarch64', 'macos', '', 'apple', 'unix'),
            "x86_64-pc-windows-msvc": ('x86_64', 'windows', 'msvc', 'pc', 'windows'),
            "x86_64-unknown-linux-gnu": ('x86_64', 'linux', 'gnu', 'unknown', 'unix'),
        }
        arch, system, env, vendor, family = fixtures[receipt["target"]]
        facts = {"target_arch": arch, "target_os": system, "target_env": env, "target_vendor": vendor,
                 "target_endian": "little", "target_pointer_width": "64", "target_family": family}
        (self.frame / G.CFG_OUTPUT).write_text("".join(f'{key}={json.dumps(value)}\n' for key, value in facts.items()) + family + "\n")
        receipt["cfg_sha256"] = E.sha(self.frame / G.CFG_OUTPUT)
        for record in [receipt["cfg"], *receipt["graphs"].values()]:
            record["cfg_sha256"] = receipt["cfg_sha256"]
        receipt["cfg"].update(target=receipt["target"], command=G.cfg_command(receipt["target"]),
                              selection_sha256=receipt["selection_sha256"])
        context = E.read_json(self.frame / G.CONTEXT_OUTPUT)
        context["binding"] = G.context_binding(receipt, self.frame)
        (self.frame / G.CONTEXT_OUTPUT).write_text(json.dumps(context))
        for record in [receipt, receipt["cfg"], *receipt["graphs"].values()]:
            record["context_sha256"] = E.sha(self.frame / G.CONTEXT_OUTPUT)

    def reject(self, text=None):
        result = A.run(self.frame, root=self.root)
        self.assertFalse(result["ok"], result)
        if text:
            self.assertTrue(any(text in error for error in result["errors"]), result["errors"])

    def test_fixed_saved_input_control_passes_without_running_sdk(self):
        self.assertTrue(self.work.is_relative_to(A.ROOT / "tmp/acceptance"))
        result = A.run(self.frame, root=self.root)
        self.assertTrue(result["ok"], result["errors"])

    def test_f1_lock_identity_omitted_from_metadata_rejected(self):
        self.metadata["packages"].pop()
        self.metadata["resolve"]["nodes"].pop()
        self.seal()
        self.reject("coverage")

    def test_f1_metadata_identity_not_in_lock_rejected(self):
        self.package("gix-object")["version"] = "0.66.9"
        self.seal()
        self.reject("ID/identity")

    def test_f1_before_sdk_checksum_must_match_historical_published_identity(self):
        next(item for item in self.before if item["name"] == "gix-odb")["checksum"] = "0" * 64
        self.seal()
        self.reject("before SDK checksum")

    def test_f1_fabricated_id_rejected(self):
        self.package("gix-object")["id"] = "invented-id"
        self.seal()
        self.reject("ID/identity")

    def test_f1_normal_sdk_alias_must_match_declaration(self):
        self.node("gix-object")["deps"][0]["name"] = "invented_alias"
        self.seal()
        self.reject("kind disagreement")

    def test_f1_root_sdk_cannot_become_optional_in_metadata(self):
        root = self.package("katana-parity-check")
        next(dep for dep in root["dependencies"] if dep["name"] == "gix-object")["optional"] = True
        self.seal()
        self.reject("exact/minimal")

    def test_f1_dangling_edge_rejected(self):
        self.node("gix-object")["deps"][0]["pkg"] = "missing-package"
        self.seal()
        self.reject("dangling")

    def test_f1_sdk_lock_command_edge_hidden_from_metadata_rejected(self):
        command = next(item for item in self.after if item["name"].startswith("unit-only"))
        old_name = command["name"]
        command["name"] = "gix-command"
        for item in self.before:
            if item["name"] == old_name:
                item["name"] = "gix-command"
        next(item for item in self.after if item["name"] == "gix-object")["dependencies"].append("gix-command 1.0.0")
        self.seal()
        self.reject()

    def test_f1_omitted_required_sdk_normal_edge_rejected(self):
        self.node("gix-object")["deps"].pop()
        self.seal()
        self.reject("omitted mandatory")

    def test_f1_normal_edge_absent_from_lock_rejected(self):
        next(item for item in self.after if item["name"] == "gix-object")["dependencies"].pop()
        self.seal()
        self.reject("absent from lock")

    def test_f1_normal_edge_disguised_as_dev_rejected(self):
        self.node("gix-object")["deps"][0]["dep_kinds"][0]["kind"] = "dev"
        self.seal()
        self.reject("kind disagreement")

    def test_f1_generation_wrong_metadata_hash_rejected(self):
        self.change_json("generation.json", lambda v: v.update(metadata_sha256="0" * 64))
        self.reject("generation receipt")

    def test_f1_generation_unlocked_command_rejected(self):
        self.change_json("generation.json", lambda v: v.update(command=["cargo", "metadata"]))
        self.reject("generation receipt")

    def test_f1_generation_wrong_target_rejected(self):
        self.change_json("generation.json", lambda v: v.update(target="unreviewed-target"))
        self.reject("generation receipt")

    def test_f1_generation_nonzero_exit_rejected(self):
        self.change_json("generation.json", lambda v: v.update(exit_code=1))
        self.reject("generation receipt")

    def test_f1_generation_other_frame_rejected(self):
        self.change_json("generation.json", lambda v: v.update(frame_id="other"))
        self.reject("frame disagreement")

    def test_f2_root_sha1_but_resolved_sha256_rejected(self):
        self.node("gix-hash")["features"].append("sha256")
        self.seal()
        self.reject("feature/backend")

    def test_f2_other_path_resolved_sha256_with_sha2_edge_rejected(self):
        self.node("gix-hash")["features"].append("sha256")
        destination = self.package("sha2")
        self.node("gix-hash")["deps"].append({"name": "sha2", "pkg": destination["id"], "dep_kinds": [{"kind": None}]})
        self.package("gix-hash")["dependencies"].append({"name": "sha2", "req": "^0.11.0", "kind": None, "optional": True})
        for records in (self.before, self.after):
            next(item for item in records if item["name"] == "gix-hash")["dependencies"].append("sha2 0.11.0")
        self.seal()
        self.reject("feature/backend")

    def test_f2_sirocco_backend_union_rejected(self):
        self.node("gix-zlib")["features"].append("sirocco")
        self.seal()
        self.reject("feature/backend")

    def test_f2_pack_generate_streaming_cache_rejected(self):
        for feature in ("generate", "streaming-input", "pack-cache-lru-static", "parallel"):
            with self.subTest(feature=feature):
                node = self.node("gix-pack")
                node["features"] = ["sha1", feature]
                self.seal()
                result = A.run(self.frame, report=f"feature-{feature}.json", root=self.root)
                self.assertFalse(result["ok"])

    def test_f2_signature_command_feature_rejected(self):
        self.node("gix-object")["features"].append("signature")
        self.seal()
        self.reject("feature/backend")

    def test_f2_empty_hash_default_feature_is_not_blanket_denied(self):
        self.node("gix-hash")["features"].append("default")
        self.seal()
        self.assertTrue(A.run(self.frame, root=self.root)["ok"])

    def test_f2_backend_checksum_disable_feature_rejected(self):
        self.node("zlib-rs")["features"].append("__internal-fuzz-disable-checksum")
        self.seal()
        self.reject("zlib-rs backend")

    def test_f2_backend_required_allocator_features_are_preserved(self):
        self.assertEqual(set(self.node("zlib-rs")["features"]), {"default", "std", "rust-allocator", "c-allocator"})
        self.assertTrue(A.run(self.frame, root=self.root)["ok"])

    def test_f1_arbitrary_migrated_record_field_rejected(self):
        next(item for item in self.after if item["name"] == "gix-odb")["unreviewed"] = "field"
        self.seal()
        self.reject("unexpected SDK lock record field")

    def test_f5_duplicate_metadata_package_id_both_orders_rejected(self):
        for first in (True, False):
            with self.subTest(first=first):
                bad = copy.deepcopy(self.package("gix-object"))
                bad["rust_version"] = "1.99"
                self.metadata["packages"].insert(0 if first else len(self.metadata["packages"]), bad)
                self.seal()
                result = A.run(self.frame, report=f"duplicate-package-{first}.json", root=self.root)
                self.assertFalse(result["ok"])
                self.metadata["packages"].remove(bad)

    def test_f5_duplicate_node_id_rejected(self):
        for first in (True, False):
            with self.subTest(first=first):
                bad = copy.deepcopy(self.node("gix-object"))
                bad["features"] = ["sha256"]
                self.metadata["resolve"]["nodes"].insert(0 if first else len(self.metadata["resolve"]["nodes"]), bad)
                self.seal()
                result = A.run(self.frame, report=f"duplicate-node-{first}.json", root=self.root)
                self.assertFalse(result["ok"])
                self.metadata["resolve"]["nodes"].remove(bad)

    def test_f5_duplicate_receipt_key_same_or_conflicting_both_orders(self):
        for raw in ('{"key":null,"key":"value"}', '{"key":"value","key":null}', '{"key":1,"key":1}', '{"nested":{"key":1,"key":1}}'):
            with self.subTest(raw=raw):
                with self.assertRaisesRegex(ValueError, "duplicate JSON"):
                    E.loads(raw)

    def test_f5_raw_duplicate_receipt_rejected_by_disk_entry(self):
        path = self.frame / "baseline.json"
        path.write_text(path.read_text().rstrip()[:-1] + ',"lock_sha256":null}')
        self.reject("duplicate JSON")

    def test_f5_raw_duplicate_metadata_resolve_rejected(self):
        path = self.frame / "metadata.json"
        path.write_text(path.read_text().rstrip()[:-1] + ',"resolve":null}')
        self.change_json("generation.json", lambda v: v.update(metadata_sha256=E.sha(path)))
        self.reject("duplicate JSON")

    def test_f5_duplicate_sparse_record_rejected(self):
        path = self.work / "sparse.jsonl"
        item = {"name": "unit", "vers": "1.0.0"}
        path.write_text(json.dumps(item) + "\n" + json.dumps(item) + "\n")
        with self.assertRaisesRegex(ValueError, "duplicate sparse"):
            E.sparse(path, "unit", "1.0.0")

    def test_f5_sparse_duplicate_json_key_rejected(self):
        path = self.work / "sparse.jsonl"
        path.write_text('{"name":"unit","vers":"1.0.0","yanked":true,"yanked":false}\n')
        with self.assertRaisesRegex(ValueError, "duplicate JSON"):
            E.sparse(path, "unit", "1.0.0")

    def test_f6_metadata_malformed_and_patch_above_msrv_rejected(self):
        for value in ("", "1.88garbage", "1.95.1", 195, True, "01.95", "1.95.0-beta"):
            with self.subTest(value=value):
                self.package("gix-object")["rust_version"] = value
                self.seal()
                result = A.run(self.frame, report=f"msrv-{str(value).replace('.', '_')}.json", root=self.root)
                self.assertFalse(result["ok"])

    def test_f6_sparse_malformed_and_patch_above_msrv_rejected(self):
        for value in ("", "1.88garbage", "1.95.1", [], "1.95.0-beta"):
            with self.subTest(value=value):
                data = copy.deepcopy(self.data)
                item = data["sdk"]["gix-hash"]
                path = self.work / "changed-sparse.jsonl"
                record = E.sparse(C.DATA_DIR / item["sparse"], "gix-hash", item["version"])
                record["rust_version"] = value
                path.write_text(json.dumps(record) + "\n")
                item["sparse"] = str(path)
                with self.assertRaises(ValueError):
                    E.registry(data, C.DATA_DIR)

    def test_f6_full_msrv_boundary_forms_pass(self):
        for value in ("1.95", "1.95.0"):
            with self.subTest(value=value):
                self.package("gix-object")["rust_version"] = value
                self.seal()
                self.assertTrue(A.run(self.frame, report=f"boundary-{value}.json", root=self.root)["ok"])
                self.assertEqual(E.msrv(value), "known")

    def test_f6_sparse_boundary_forms_use_the_same_three_component_parser(self):
        path = self.work / "boundary-sparse.jsonl"
        for value in ("1.95", "1.95.0"):
            with self.subTest(value=value):
                path.write_text(json.dumps({"name": "unit", "vers": "1.0.0", "rust_version": value}) + "\n")
                self.assertEqual(E.msrv(E.sparse(path, "unit", "1.0.0")["rust_version"]), "known")

    def test_f5_duplicate_contract_and_registry_nested_keys_are_not_last_wins(self):
        for raw in ('{"sdk":{"x":1,"x":1}}', '{"gix-hash":{"archive":"old","archive":"new"}}'):
            with self.subTest(raw=raw):
                with self.assertRaisesRegex(ValueError, "duplicate JSON"):
                    E.loads(raw)

    def test_f6_unknown_msrv_remains_pending(self):
        self.package("gix-object")["rust_version"] = None
        self.seal()
        result = A.run(self.frame, root=self.root)
        self.assertFalse(result["ok"])
        self.assertEqual(result["status"], "pending")

    def test_f6_sparse_unknown_msrv_is_pending_not_malformed(self):
        data = copy.deepcopy(self.data)
        item = data["sdk"]["gix-hash"]
        record = E.sparse(C.DATA_DIR / item["sparse"], "gix-hash", item["version"])
        record["rust_version"] = None
        path = self.work / "unknown-msrv-sparse.jsonl"
        path.write_text(json.dumps(record) + "\n")
        item["sparse"] = str(path)
        self.assertTrue(any("sparse" in unknown for unknown in E.registry(data, C.DATA_DIR)))

    def test_f7_contract_cannot_be_selected_from_cli(self):
        self.assertNotIn("--contract", A.main.__code__.co_consts)
        self.assertEqual(C.ACTIVE, self.data["id"])

    def test_f8_report_input_collision_preserves_input(self):
        before = (self.frame / "metadata.json").read_bytes()
        with self.assertRaises(ValueError):
            A.run(self.frame, report="metadata.json", root=self.root)
        self.assertEqual((self.frame / "metadata.json").read_bytes(), before)

    def test_f8_existing_report_not_overwritten(self):
        path = self.frame / "audit.json"
        path.write_text("existing output")
        with self.assertRaises(ValueError):
            A.run(self.frame, root=self.root)
        self.assertEqual(path.read_text(), "existing output")

    def test_f8_symlink_report_preserves_target(self):
        path = self.frame / "baseline.json"
        before = path.read_bytes()
        (self.frame / "audit.json").symlink_to(path)
        with self.assertRaises(ValueError):
            A.run(self.frame, root=self.root)
        self.assertEqual(path.read_bytes(), before)

    def test_f8_hardlink_report_preserves_target(self):
        path = self.frame / "metadata.json"
        before = path.read_bytes()
        os.link(path, self.frame / "audit.json")
        with self.assertRaises(ValueError):
            A.run(self.frame, root=self.root)
        self.assertEqual(path.read_bytes(), before)

    def test_f8_absolute_or_parent_report_rejected(self):
        for case in ("absolute", "parent", "nested"):
            with self.subTest(case=case):
                report = {
                    "absolute": str(self.root / "Cargo.toml"),
                    "parent": "../contract.json",
                    "nested": "controller/audit.json",
                }[case]
                with self.assertRaises(ValueError):
                    A.run(self.frame, report=report, root=self.root)

    def test_f8_frame_symlink_rejected(self):
        link = self.work / "frame-link"
        link.symlink_to(self.frame, target_is_directory=True)
        with self.assertRaises(ValueError):
            A.run(link, root=self.root)

    def test_f8_input_changed_before_finalize_is_not_pass(self):
        state = A.snapshot([self.frame / "metadata.json"])
        with (self.frame / "metadata.json").open("a") as stream:
            stream.write("\n")
        with self.assertRaisesRegex(ValueError, "changed during audit"):
            A.unchanged(state)

    def test_baseline_old_kuc_not_used_for_new_kuc(self):
        next(item for item in self.before if item["name"] == "katana-ui-core")["version"] = "0.4.2"
        self.seal()
        self.reject("wrong post-parent")

    def test_protected_kuc_checksum_change_rejected(self):
        next(item for item in self.after if item["name"] == "katana-ui-core")["checksum"] = "b" * 64
        self.seal()
        self.reject("protected/non-migration")

    def test_source17_changed_even_if_resealed_is_rejected(self):
        with (self.root / "Cargo.toml").open("a") as stream:
            stream.write("\n")
        self.seal()
        self.reject("source17 differs")

    def test_unsealed_baseline_rejected(self):
        self.change_json("baseline.json", lambda v: v.update(lock_sha256=None))
        self.reject("baseline receipt")
