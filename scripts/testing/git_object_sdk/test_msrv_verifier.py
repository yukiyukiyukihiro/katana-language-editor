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
from .prefixedsupport.msrv_verifier_capture import CaptureFixture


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
