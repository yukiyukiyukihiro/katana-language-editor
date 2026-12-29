import ast
import inspect
import json
from pathlib import Path
import tempfile
import unittest
from . import acceptance as Acceptance, audit, contract
from . import msrv_capture as Capture, msrv_capture_context as C, msrv_capture_io as IO
from . import msrv_files as F, msrv_git as G, msrv_git_alias as A
from . import msrv_git_collect as Collector, msrv_git_verify as V, msrv_state as State
from .test_git_alias_proof import reviewed_fixtures


PORTABLE = frozenset({
    "test_existing_files_maps_remain_strict_regular",
    "test_serialization_adds_no_generic_receipt_recursion_edge",
    "test_old_plan_capture_receipt_and_registry_contracts_unchanged",
    "test_normal_required_pairs_and_subtests_complete",
})


class AliasJoinContract:
    def make_inputs(self, directory):
        root = Path(directory).resolve(strict=True)
        manifest, source, external = root / "Cargo.toml", root / "lib.rs", root / "external.rs"
        for p in (manifest, source, external):
            p.write_bytes(p.name.encode())
        frozen = F.inventory([manifest, source, external])
        return manifest, source, frozen

    def alias_payload(self):
        value = {"schema": A.SOURCE, "root": "/not-opened/package", "manifest_path": "/not-opened/package/Cargo.toml",
                 "targets": [], "checksum_file": None, "source_seal_sha256": "a" * 64,
                 "files": {"Cargo.toml": "b" * 64}, "checkout_root": "/not-opened", "revision": "c" * 40,
                 "package_path": "package", "proof_sha256": "d" * 64, "admin_sha256": "e" * 64}
        return value

    def assert_no_recursion(self, root, phase, value):
        envelope = {"phase": phase, "ancillary_sources": {"pid": value}}
        self.assertEqual(IO.receipt_files(envelope, root), {})
        self.assertEqual(IO.receipt_closure(envelope, root), {})
        self.assertEqual(F.refs(envelope), {})
        self.assertEqual(F.canonical(envelope), F.canonical(F.decode(json.dumps(envelope))))

    def assert_order(self):
        source = inspect.getsource(Acceptance.run)
        self.assertLess(source.index("bootstrap_collect(frame, _alias=True)"), source.index('state = classify'))
        self.assertIn("binding(frame, check_frame(frame)[1])", source)
        self.assertIn("raw_state(raw, plan, expected_binding)", inspect.getsource(State.verify))

    def assert_case_os(self, submitted, identifier):
        owner, method = identifier.split("::", 1)[1].split(".", 1)
        expected_os = ["linux", "macos", "windows"] if owner == "AliasSchemaTests" or (
            owner == "AliasJoinTests" and method in PORTABLE) else ["macos"]
        self.assertEqual(submitted[identifier]["required_os"], expected_os)

    def assert_fixed_entries(self):
        self.assertIn("Collect.collect_alias_and_source_map", inspect.getsource(Acceptance.bootstrap_collect))
        self.assertIn("Verify.revalidate_alias_and_source_map", inspect.getsource(Acceptance._complete_git_sources))
        self.assertIn("_alias=True", inspect.getsource(Acceptance.complete_alias_git_sources))
        self.assertIn("bootstrap_collect(frame, _alias=True)", inspect.getsource(Acceptance.run))
        self.assertIn("frame=frame", inspect.getsource(Acceptance.run))
        projection_source = inspect.getsource(A.package_projection)
        self.assertIn("A.check_frame(frame)", projection_source)
        self.assertIn("A.binding(frame, local)", projection_source)
        self.assertIn("V.revalidate_alias_and_source_map", projection_source)
        self.assertNotIn("resolver_passed", projection_source)

    def assert_projection_boundary(self):
        self.assertEqual(inspect.getsource(Capture).count("C.plan_source_observations(plan, frozen, frame=frame)"), 2)
        f, frozen, plan = self.fixture()
        with self.assertRaises((ValueError, OSError, KeyError)):
            A.package_projection(f.frame, f.package["id"], f.root, frozen)
        other = f.path / "other-frame"
        other.mkdir()
        with self.unit_frame_boundary(f):
            with self.assertRaisesRegex(ValueError, "unit frame envelope"):
                A.package_projection(other, f.package["id"], f.root, frozen)

    def assert_no_legacy_schema(self, filename, schema):
        g, frozen, plan = self.fixture()
        path = g.frame / filename
        value = F.load(path)
        value["schema"] = schema
        path.write_text(json.dumps(value))
        g.reseal()
        with self.assertRaisesRegex(ValueError, "v2 Git proof/admin"):
            self.observations(g, frozen, plan)

    def assert_contract_ownership(self, root, before):
        self.assertEqual(len(audit.INPUTS), 10)
        self.assertIn("kle-sdk-msrv-capture-v1", inspect.getsource(State.verify))
        self.assertIn("kle-sdk-git-collector-v3", inspect.getsource(V._revalidate))
        self.assertIn("kle-sdk-git-objects-v1", inspect.getsource(G.source_map))
        legacy = inspect.getsource(Collector.collect_and_source_map)
        self.assertNotIn("_alias=True", legacy)
        self.assertEqual(C.registry_inventory.__module__, C.__name__)
        active = contract.DATA_DIR / (contract.ACTIVE + '.json')
        self.assertEqual(F.sha(active), before[active.relative_to(root).as_posix()])

    def reviewed_cases(self):
        root = Path(__file__).resolve().parents[3]
        sdk = root / "scripts/testing/git_object_sdk"
        ids, portable, real = [], [], []
        for filename in ("test_git_alias_proof.py", "test_msrv_git_alias_join.py"):
            tree = ast.parse((sdk / filename).read_bytes())
            for cls in [n for n in tree.body if isinstance(n, ast.ClassDef) and n.name in ("AliasProofTests", "AliasSchemaTests", "AliasJoinTests")]:
                for method in [n for n in cls.body if isinstance(n, ast.FunctionDef) and n.name.startswith("test_")]:
                    identifier = "scripts/testing/git_object_sdk/" + filename + "::" + cls.name + "." + method.name
                    ids.append(identifier)
                    (portable if cls.name == "AliasSchemaTests" or (cls.name == "AliasJoinTests" and method.name in PORTABLE) else real).append(identifier)
                    self.assertFalse(method.decorator_list)
                    self.assertFalse(any(isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute) and n.func.attr in ("skipTest", "waitForTimeout") for n in ast.walk(method)))
        self.assertEqual((len(ids), len(portable), len(real)), (32, 10, 22))
        self.assertEqual(len(set(ids)), 32)
        manifest = reviewed_fixtures(root)
        submitted = {row["source_id"]: row for row in manifest["tests"]}
        self.assertEqual(len(submitted), len(manifest["tests"]))
        self.assertTrue(set(ids).issubset(submitted))
        return ids, portable, real, submitted

    def additional_cases(self, submitted, ids):
        sdk = Path(__file__).resolve().parent
        additional = set()
        for filename in ("test_git_alias_proof.py", "test_msrv_git_alias_join.py"):
            tree = ast.parse((sdk / filename).read_bytes())
            for cls in tree.body:
                if isinstance(cls, ast.ClassDef) and cls.name in ("AliasAuthorityRegressionTests", "AliasCallEdgeRegressionTests"):
                    for method in cls.body:
                        if isinstance(method, ast.FunctionDef) and method.name.startswith("test_"):
                            additional.add("scripts/testing/git_object_sdk/" + filename + "::" + cls.name + "." + method.name)
        self.assertEqual(len(additional), 10)
        self.assertEqual(set(submitted), set(ids) | additional)
        return additional

    def assert_pair_ownership(self):
        from runner_platform import normal_unit as N
        from runner_platform.common import InventoryError
        root = Path(__file__).resolve().parents[3]
        policy = F.load(root / "scripts/testing/runner_platform/policy.json")
        # この候補はdomainを変更しない。親はreal anchorとportable anchorの組を使い実配線する。
        anchor = "scripts/testing/git_object_sdk/test_git_v2.py::GitV2.test_production_fixed_entry_and_independent_verifier"
        self.assertEqual(set(policy["sources"][anchor]["required_os"]), {"macos"})
        anchor = "scripts/testing/git_object_sdk/test_msrv_capture.py::FileTests.test_path_and_hash"
        self.assertEqual(set(policy["sources"][anchor]["required_os"]), {"linux", "macos", "windows"})
        with tempfile.TemporaryDirectory() as directory:
            def skipped():
                raise unittest.SkipTest("unit verifies skip cannot fulfill required pair")
            case = unittest.FunctionTestCase(skipped)
            source = "required-probe"
            plan = {"host_os": "windows", "required_pairs": [[source, "windows"]],
                    "selected": [source], "not_required": [], "subtest_cases": {source: []},
                    "runtime_to_source": {case.id(): source}}
            with self.assertRaises(InventoryError):
                N.run_selected(plan, unittest.TestSuite([case]), Path(directory) / "skipped.json")
