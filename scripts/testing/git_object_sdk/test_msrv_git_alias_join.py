"""R2 boundary units; outer frame doubles are NOT full SDK/native acceptance."""

import ast
from contextlib import contextmanager, ExitStack
from copy import deepcopy
import hashlib
import inspect
import io
import json
from pathlib import Path
import tempfile
import tarfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from . import acceptance as Acceptance, audit, contract
from . import msrv_capture as Capture, msrv_capture_context as C, msrv_capture_io as IO
from . import msrv_files as F, msrv_git as G, msrv_git_alias as A
from . import msrv_git_collect as Collector, msrv_git_verify as V, msrv_join as J, msrv_state as State
from .prefixedsupport.normal_entry_fixtures import module_fixture
from .test_git_alias_proof import AliasFixture, reviewed_fixtures

PORTABLE = frozenset({
    "test_existing_files_maps_remain_strict_regular",
    "test_serialization_adds_no_generic_receipt_recursion_edge",
    "test_old_plan_capture_receipt_and_registry_contracts_unchanged",
    "test_normal_required_pairs_and_subtests_complete",
})


def setUpModule():
    global RUN
    RUN = module_fixture(__file__).run


def classify(identifier):
    return "sdk-git-alias-join-portable" if identifier.rsplit(".", 1)[-1] in PORTABLE else "sdk-git-alias-join-real"


class AliasJoinTests(unittest.TestCase):
    def fixture(self):
        f = AliasFixture(RUN / "scratch")
        frozen = f.collect()
        F.dump(f.frame / "metadata.json", f.metadata)
        source = f.package["source"]
        F.write(f.frame / "after.toml", ("version = 4\n[[package]]\nname = 'tiny'\nversion = '1.0.0'\nsource = '" + source + "'\n").encode())
        F.dump(f.frame / "msrv-source-seal.json", {"schema": "unit-frame-envelope-only", "files": frozen})
        f.unit_frame_pins = F.inventory([f.frame / "metadata.json", f.frame / "after.toml", f.frame / "msrv-source-seal.json"])
        unit = {"package_id": f.package["id"], "source": source, "manifest_path": f.package["manifest_path"],
                "target": {"src_path": str(f.root / "src/lib.rs")},
                "source_seal_sha256": F.sha(f.frame / "msrv-source-seal.json")}
        plan = {"units": [], "ancillary_catalog": [unit], "binding": {"source_seal_sha256": unit["source_seal_sha256"]},
                "consumer": {"package_id": "local-consumer"}}
        return f, frozen, plan

    @contextmanager
    def unit_frame_boundary(self, f):
        # 本unitだけ外側resource/SDK17 envelopeを代替する。Git認証経路は実装のまま。
        def check(frame):
            if frame != f.frame or F.inventory(f.unit_frame_pins) != f.unit_frame_pins:
                raise ValueError("unit frame envelope changed")
            return None, {}

        def binding(frame, local):
            check(frame)
            return {"source_seal_sha256": F.sha(frame / "msrv-source-seal.json")}

        with patch.object(Acceptance, "check_frame", side_effect=check), patch.object(Acceptance, "binding", side_effect=binding):
            yield

    def observations(self, f, frozen, plan):
        with self.unit_frame_boundary(f):
            return C.plan_source_observations(plan, frozen, frame=f.frame)

    def capture(self, f, frozen, plan):
        sources, ancillary, files, checksums = self.observations(f, frozen, plan)
        complete = {**frozen, **files}
        return {"sources": sources, "ancillary_sources": ancillary, "files_before": complete,
                "files_after": deepcopy(complete), "checksum_observations": checksums}

    def test_source_observation_four_tuple_and_v2_git_variant(self):
        f, frozen, plan = self.fixture()
        result = self.observations(f, frozen, plan)
        self.assertIs(type(result), tuple)
        self.assertEqual(len(result), 4)
        sources, ancillary, files, checksums = result
        self.assertEqual((sources, checksums), ({}, {}))
        descriptor = ancillary[f.package["id"]]
        self.assertEqual(set(descriptor), set("schema root manifest_path targets checksum_file source_seal_sha256 files checkout_root revision package_path proof_sha256 admin_sha256".split()))
        self.assertEqual(descriptor["schema"], A.SOURCE)
        self.assertEqual(descriptor["proof_sha256"], F.sha(f.frame / "git-source-proof.json"))
        self.assertEqual(descriptor["admin_sha256"], F.sha(f.frame / "git-source-admin.json"))
        self.assertEqual(descriptor["targets"], [str(f.root / "src/lib.rs")])
        self.assertIn(str(f.checkout / "README.md"), files)
        self.assertNotIn(str(f.root / "README.md"), files)
        self.assertEqual(descriptor["files"], {Path(p).relative_to(f.root).as_posix(): h for p, h in files.items() if Path(p).is_relative_to(f.root)})
        capture = self.capture(f, frozen, plan)
        with self.unit_frame_boundary(f):
            J.ancillary_sources(plan, capture, frame=f.frame)

    def test_package_root_is_not_checkout_and_external_files_have_no_parent_keys(self):
        f, frozen, plan = self.fixture()
        _, ancillary, files, _ = self.observations(f, frozen, plan)
        value = ancillary[f.package["id"]]
        self.assertNotEqual(value["root"], value["checkout_root"])
        self.assertEqual(value["package_path"], "winit")
        self.assertTrue(all(".." not in Path(p).parts and not Path(p).is_absolute() for p in value["files"]))
        self.assertIn(str(f.checkout / "LICENSE"), files)
        with self.unit_frame_boundary(f):
            with self.assertRaisesRegex(ValueError, "metadata/package root"):
                A.package_projection(f.frame, f.package["id"], f.checkout, frozen)

    def test_existing_files_maps_remain_strict_regular(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            manifest, source, external = root / "Cargo.toml", root / "lib.rs", root / "external.rs"
            for p in (manifest, source, external):
                p.write_bytes(p.name.encode())
            frozen = F.inventory([manifest, source, external])
            for phase in ("freeze", "before", "after", "final"):
                with self.subTest(phase=phase):
                    self.assertEqual(F.inventory(frozen), frozen)
                    self.assertEqual({p: IO.sha(p) for p in frozen}, frozen)
            plan = {"units": [], "ancillary_catalog": [{"package_id": "git-tiny", "source": "git+https://example.invalid/tiny#" + "a" * 40,
                    "manifest_path": str(manifest), "target": {"src_path": str(source)}, "source_seal_sha256": "b" * 64}],
                    "binding": {"source_seal_sha256": "b" * 64}}
            result = C.plan_source_observations(plan, frozen)
            self.assertEqual(len(result), 4)
            self.assertEqual(result[2], frozen)
            self.assertEqual(set(result[1]["git-tiny"]), set("root manifest_path targets checksum_file source_seal_sha256 files".split()))
        self.assertIn("values.update(input_map(frame", inspect.getsource(Acceptance.complete_freeze))
        self.assertIn("complete_freeze(frame", inspect.getsource(Acceptance.final_files))

    def test_serialization_adds_no_generic_receipt_recursion_edge(self):
        value = {"schema": A.SOURCE, "root": "/not-opened/package", "manifest_path": "/not-opened/package/Cargo.toml",
                 "targets": [], "checksum_file": None, "source_seal_sha256": "a" * 64,
                 "files": {"Cargo.toml": "b" * 64}, "checkout_root": "/not-opened", "revision": "c" * 40,
                 "package_path": "package", "proof_sha256": "d" * 64, "admin_sha256": "e" * 64}
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for phase in ("source-preflight", "capture"):
                with self.subTest(phase=phase):
                    envelope = {"phase": phase, "ancillary_sources": {"pid": value}}
                    self.assertEqual(IO.receipt_files(envelope, root), {})
                    self.assertEqual(IO.receipt_closure(envelope, root), {})
                    self.assertEqual(F.refs(envelope), {})
                    self.assertEqual(F.canonical(envelope), F.canonical(F.decode(json.dumps(envelope))))
            bad = {**value, "proof": {"path": str(root / "missing"), "sha256": "0" * 64}}
            with self.assertRaises((ValueError, OSError)):
                IO.receipt_files(bad, root)

    def test_missing_required_target_or_alias_artifact_freeze_rejected(self):
        for missing in ("target", "proof", "admin", "alias_record"):
            with self.subTest(missing=missing):
                f, frozen, plan = self.fixture()
                if missing == "alias_record":
                    f.change_json("git-source-admin.json", lambda r: r["aliases"].pop("winit/README.md"))
                    frozen.update(F.inventory([f.frame / "git-source-admin.json", f.frame / "git-collector-receipt.json"]))
                    pattern = "alias admin/source"
                else:
                    filename = {"target": f.checkout / "README.md", "proof": f.frame / "git-source-proof.json", "admin": f.frame / "git-source-admin.json"}[missing]
                    frozen.pop(str(filename))
                    pattern = "missing from parent freeze"
                with self.assertRaisesRegex(ValueError, pattern):
                    self.observations(f, frozen, plan)

    def test_ancillary_join_rederives_proof_not_submitted_expected_facts(self):
        for case in ("target_and_seals", "admitted", "resolver_passed"):
            with self.subTest(case=case):
                f, frozen, plan = self.fixture()
                capture = self.capture(f, frozen, plan)
                if case == "target_and_seals":
                    target = f.checkout / "README.md"
                    target.write_bytes(b"changed yet fully resealed")
                    checksum = F.sha(target)
                    capture["files_before"][str(target)] = checksum
                    capture["files_after"][str(target)] = checksum
                    f.change_json("git-source-admin.json", lambda r: r["files"][str(target)].update(sha256=checksum, size=target.stat().st_size))
                    for p in (f.frame / "git-source-admin.json", f.frame / "git-collector-receipt.json"):
                        capture["files_before"][str(p)] = capture["files_after"][str(p)] = F.sha(p)
                    capture["ancillary_sources"][f.package["id"]]["admin_sha256"] = F.sha(f.frame / "git-source-admin.json")
                else:
                    capture["ancillary_sources"][f.package["id"]][case] = True
                with self.unit_frame_boundary(f):
                    with self.assertRaisesRegex(ValueError, "blob/source|independent v2 Git descriptor"):
                        J.ancillary_sources(plan, capture, frame=f.frame)

    def test_production_uses_fixed_v2_entries_no_legacy_fallback(self):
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
        for function in (C.plan_source_observations, J.join, J.ancillary_sources, State.verify):
            with self.subTest(function=function.__name__):
                parameter = inspect.signature(function).parameters["frame"]
                self.assertEqual(parameter.kind, inspect.Parameter.KEYWORD_ONLY)
                self.assertIsNone(parameter.default)
        self.assertEqual(inspect.getsource(Capture).count("C.plan_source_observations(plan, frozen, frame=frame)"), 2)
        f, frozen, plan = self.fixture()
        with self.assertRaises((ValueError, OSError, KeyError)):
            A.package_projection(f.frame, f.package["id"], f.root, frozen)
        other = f.path / "other-frame"
        other.mkdir()
        with self.unit_frame_boundary(f):
            with self.assertRaisesRegex(ValueError, "unit frame envelope"):
                A.package_projection(other, f.package["id"], f.root, frozen)
        for filename, schema in (("git-source-proof.json", "kle-sdk-git-objects-v1"), ("git-source-admin.json", "kle-sdk-git-admin-v1")):
            with self.subTest(filename=filename):
                g, frozen, plan = self.fixture()
                path = g.frame / filename
                value = F.load(path)
                value["schema"] = schema
                path.write_text(json.dumps(value))
                g.reseal()
                with self.assertRaisesRegex(ValueError, "v2 Git proof/admin"):
                    self.observations(g, frozen, plan)

    def test_alias_and_target_rechecked_before_after_and_final(self):
        for mutation in ("raw", "target"):
            for phase in ("pre", "post", "final"):
                with self.subTest(mutation=mutation, phase=phase):
                    f, frozen, plan = self.fixture()
                    capture = self.capture(f, frozen, plan)
                    if mutation == "raw":
                        f.retire("winit/README.md")
                        (f.root / "README.md").symlink_to("../LICENSE")
                    else:
                        (f.checkout / "README.md").write_bytes(b"changed")
                    if phase in ("pre", "post"):
                        with self.assertRaisesRegex(ValueError, "alias live|blob/source"):
                            self.observations(f, frozen, plan)
                    else:
                        with self.unit_frame_boundary(f):
                            with self.assertRaisesRegex(ValueError, "alias live|blob/source"):
                                J.ancillary_sources(plan, capture, frame=f.frame)
        source = inspect.getsource(Acceptance.run)
        self.assertLess(source.index("bootstrap_collect(frame, _alias=True)"), source.index('state = classify'))
        self.assertIn("binding(frame, check_frame(frame)[1])", source)
        self.assertIn("raw_state(raw, plan, expected_binding)", inspect.getsource(State.verify))

    def test_old_plan_capture_receipt_and_registry_contracts_unchanged(self):
        root = Path(__file__).resolve().parents[3]
        before = {row['path']: row['sha256'] for row in reviewed_fixtures(root)['original164']}
        preserved = ("audit.py", "contract.py", "msrv_adapter.py", "msrv_files.py", "msrv_capture_io.py", "msrv_git.py", "msrv_plan.py", "msrv_messages.py")
        for name in preserved:
            with self.subTest(name=name):
                relative = "scripts/testing/git_object_sdk/" + name
                self.assertEqual(F.sha(root / relative), before[relative])
        self.assertEqual(len(audit.INPUTS), 10)
        self.assertIn("kle-sdk-msrv-capture-v1", inspect.getsource(State.verify))
        self.assertIn("kle-sdk-git-collector-v3", inspect.getsource(V._revalidate))
        self.assertIn("kle-sdk-git-objects-v1", inspect.getsource(G.source_map))
        legacy = inspect.getsource(Collector.collect_and_source_map)
        self.assertNotIn("_alias=True", legacy)
        self.assertEqual(C.registry_inventory.__module__, C.__name__)
        active = contract.DATA_DIR / (contract.ACTIVE + '.json')
        self.assertEqual(F.sha(active), before[active.relative_to(root).as_posix()])

    def test_normal_required_pairs_and_subtests_complete(self):
        from runner_platform import normal_unit as N
        from runner_platform.common import InventoryError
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
        for identifier in ids:
            with self.subTest(source_id=identifier):
                owner, method = identifier.split("::", 1)[1].split(".", 1)
                expected_os = ["linux", "macos", "windows"] if owner == "AliasSchemaTests" or (
                    owner == "AliasJoinTests" and method in PORTABLE) else ["macos"]
                self.assertEqual(submitted[identifier]["required_os"], expected_os)
        self.assertEqual(sum(len(submitted[i]["required_os"]) for i in ids), 52)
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
        for identifier in additional:
            with self.subTest(additional_id=identifier):
                self.assertEqual(submitted[identifier]["required_os"], ["macos"])
        self.assertEqual(sum(len(row["required_os"]) for row in submitted.values()), 62)
        for system in ("linux", "macos", "windows"):
            with self.subTest(system=system):
                selected = sorted(portable + (real if system == "macos" else []))
                plan = {"selected": selected, "host_os": system}
                completed = [[identifier, system] for identifier in selected]
                N.verify_completed(plan, completed)
                for case, bad in (("missing", completed[:-1]), ("extra", completed + [["foreign", system]]),
                                  ("duplicate", completed + completed[:1]), ("incomplete", [])):
                    with self.subTest(case=case):
                        with self.assertRaises(InventoryError):
                            N.verify_completed(plan, bad)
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


class AliasCallEdgeRegressionTests(unittest.TestCase):
    @contextmanager
    def outer_unit(self):
        """SDK17/resource/consumer/compiler envelopeだけを小さくする。Gitとsealは実処理。"""
        f = AliasFixture(RUN / "scratch")
        f.collect()
        F.dump(f.frame / "metadata.json", f.metadata)
        F.dump(f.frame / "generation.json", {"frame_id": "unit-frame", "run_id": "unit-run"})
        F.dump(f.frame / "freeze.json", {"controller_files": {}})
        F.dump(f.frame / "sdk-pin-selection.json", {})
        F.write(f.frame / "after.toml", ("version = 4\n[[package]]\nname = 'tiny'\nversion = '1.0.0'\nsource = '" + f.package["source"] + "'\n").encode())
        for name in ("generation-attempt-consumed.json", "metadata-generation-started.json", "outer-preflight.json"):
            F.dump(f.frame / name, {"unit": name})
        for name in ("source-paths.sorted.nul", "source.sha256"):
            F.write(f.path / name, b"unit outer source envelope\n")
        for name in ("generated-output-seal.json", "fresh-start.json", "edit-freeze-lease.json", "startup-ready-receipt.json"):
            F.dump(f.path / name, {"unit": name})
        f.rawdir = f.frame / "raw-audit"
        f.rawdir.mkdir()
        F.write(f.rawdir / "stdout", b"")
        F.write(f.rawdir / "stderr", b"")
        f.outer = F.inventory([f.frame / "outer-preflight.json"])
        f.inputs = F.inventory([f.frame / name for name in ("metadata.json", "after.toml")])
        f.guard = SimpleNamespace(expected_paths=lambda frame, root: {"outer-unit": f.frame / "outer-preflight.json"})
        deadline = F.load(f.frame / "git-collector-receipt.json")["deadline_ns"]

        def preflight(frame):
            self.assertEqual(frame, f.frame)
            self.assertEqual(F.inventory(f.outer), f.outer)
            return f.guard, dict(f.outer)

        def bootstrap_files(frame):
            self.assertEqual(frame, f.frame)
            self.assertEqual(F.inventory(f.outer), f.outer)
            return dict(f.outer)

        def input_map(frame, data):
            self.assertEqual(frame, f.frame)
            self.assertEqual(F.inventory(f.inputs), f.inputs)
            return dict(f.inputs)

        with ExitStack() as stack:
            stack.enter_context(patch.object(Acceptance, "check_preflight", side_effect=preflight))
            stack.enter_context(patch.object(Acceptance, "bootstrap_files", side_effect=bootstrap_files))
            stack.enter_context(patch.object(Acceptance, "bootstrap_deadline", return_value=deadline))
            stack.enter_context(patch.object(Acceptance, "input_map", side_effect=input_map))
            # 固定17/75/native guardの承認ではなく、名前を限定した外側unit境界。
            stack.enter_context(patch.object(contract, "load_contract", return_value={"id": "unit-contract", "manifest17_after": {}}))
            _, local = Acceptance.check_frame(f.frame)
            F.dump(f.frame / "msrv-source-seal.json", Acceptance.source_seal_value(f.frame, local))
            f.bound = Acceptance.binding(f.frame, local)
            f.plan = {"schema": "kle-sdk-msrv-plan-v1", "binding": f.bound, "units": [],
                      "ancillary_catalog": [{"package_id": f.package["id"], "source": f.package["source"],
                         "manifest_path": str(f.root / "Cargo.toml"), "target": {"src_path": str(f.root / "src/lib.rs")},
                         "source_seal_sha256": f.bound["source_seal_sha256"]}],
                      "host": C.HOST, "target": C.HOST, "contract_id": "unit-contract", "unknown_msrv": ["unit-unknown"],
                      "consumer": {"package_id": "unit-consumer", "workspace_root": str(f.path),
                         "root_manifest_path": str(f.root / "Cargo.toml"), "manifest_path": str(f.root / "Cargo.toml"),
                         "target": {"src_path": str(f.root / "src/lib.rs")}}}
            yield f

    def raw(self, f, *, accepted):
        report = {"schema": "kle-sdk-audit-result-v1", "errors": [], "input_sha256": dict(f.inputs),
                  "target": f.plan["target"], "contract_id": f.plan["contract_id"],
                  "status": "pass" if accepted else "pending", "ok": accepted,
                  "unknown_msrv": [] if accepted else f.plan["unknown_msrv"]}
        F.dump(f.rawdir / "report.json", report)
        raw = {"binding": f.bound, "completed": True, "exit_code": 0 if accepted else 1,
               "argv": ["unit-raw-audit"], "stdout": F.descriptor(f.rawdir / "stdout"),
               "stderr": F.descriptor(f.rawdir / "stderr"), "report": F.descriptor(f.rawdir / "report.json")}
        F.dump(f.rawdir / "receipt.json", raw)
        F.dump(f.frame / "audit.json", report)
        return raw

    def mutate(self, f, kind):
        if kind == "raw":
            f.retire("winit/README.md")
            (f.root / "README.md").symlink_to("../LICENSE")
            return "^alias live identity/raw Git blob mismatch$"
        (f.checkout / "README.md").write_bytes(b"different target bytes")
        return "^pinned Git blob/source or executable mode mismatch$"

    def assert_git_closed(self, f, values):
        authenticated = V.revalidate_alias_and_source_map(f.frame, f.metadata, f.lock)
        for path, digest in authenticated.items():
            with self.subTest(member=path):
                self.assertEqual(values.get(path), digest)
        self.assertFalse(any((Path(p).is_symlink() or not Path(p).is_file()) for p in values))
        self.assertNotIn(str(f.root / "README.md"), values)
        return authenticated

    def test_actual_check_frame_complete_freeze_final_exact_members(self):
        with self.outer_unit() as f:
            F.dump(f.frame / "msrv-plan.json", f.plan)
            self.raw(f, accepted=False)
            F.dump(f.frame / "acceptance.json", {"unit": "not SDK acceptance"})
            guard, local = Acceptance.check_frame(f.frame)
            self.assertIs(guard, f.guard)
            authenticated = self.assert_git_closed(f, local)
            frozen = Acceptance.complete_freeze(f.frame, f.bound)
            self.assert_git_closed(f, frozen)
            self.assertEqual(frozen, {**local, **f.inputs, **F.inventory(
                [f.frame / name for name in ("msrv-plan.json", "audit.json", "generation-attempt-consumed.json",
                 "metadata-generation-started.json", "msrv-source-seal.json")] +
                [f.path / name for name in ("source-paths.sorted.nul", "source.sha256", "generated-output-seal.json",
                 "fresh-start.json", "edit-freeze-lease.json")] + list(f.rawdir.iterdir()))})
            F.seal(f.frame / "raw-metadata-seal.json", frozen, schema="kle-sdk-raw-metadata-seal-v1")
            final = Acceptance.final_files(f.frame)
            self.assert_git_closed(f, final)
            additions = F.inventory([f.frame / "acceptance.json", f.frame / "raw-metadata-seal.json",
                                     f.path / "startup-ready-receipt.json"])
            self.assertEqual(final, {**frozen, **additions})
            # raw sealの各Git memberを1個ずつ落とす。全体fakeやhash loopの名前替えではない。
            seal_path = f.frame / "raw-metadata-seal.json"
            saved = seal_path.read_bytes()
            for member in authenticated:
                with self.subTest(omitted=member):
                    partial = dict(frozen)
                    partial.pop(member)
                    seal_path.write_text(json.dumps({"schema": "kle-sdk-raw-metadata-seal-v1", "files": partial}))
                    with self.assertRaisesRegex(ValueError, "^raw/metadata seal changed before final acceptance$"):
                        Acceptance.final_files(f.frame)
                    seal_path.write_bytes(saved)

    def test_actual_final_files_reauthenticates_live_alias_and_target(self):
        for kind in ("raw", "target"):
            with self.subTest(kind=kind), self.outer_unit() as f:
                F.dump(f.frame / "msrv-plan.json", f.plan)
                self.raw(f, accepted=False)
                F.dump(f.frame / "acceptance.json", {"unit": True})
                F.seal(f.frame / "raw-metadata-seal.json", Acceptance.complete_freeze(f.frame, f.bound),
                       schema="kle-sdk-raw-metadata-seal-v1")
                reason = self.mutate(f, kind)
                with self.assertRaisesRegex(ValueError, reason):
                    Acceptance.final_files(f.frame)

    def test_final_files_keeps_capture_before_and_after_members(self):
        with self.outer_unit() as f:
            F.dump(f.frame / "msrv-plan.json", f.plan)
            self.raw(f, accepted=False)
            F.dump(f.frame / "acceptance.json", {"unit": "not SDK acceptance"})
            frozen = Acceptance.complete_freeze(f.frame, f.bound)
            F.seal(f.frame / "raw-metadata-seal.json", frozen, schema="kle-sdk-raw-metadata-seal-v1")
            before, after = f.path / "ordinary-before.rs", f.path / "ordinary-after.rs"
            F.write(before, b"before member")
            F.write(after, b"after member")
            F.dump(f.frame / "msrv-capture.json", {"files_before": F.inventory([before]),
                   "files_after": F.inventory([after]), "unit": "outer producer envelope only"})
            # 別責務のnonce/resource承認だけを代替し、final_filesの各member取込みは実処理。
            with patch.object(Acceptance, "producer_manifest", return_value={}) as outer_producer:
                final = Acceptance.final_files(f.frame)
            outer_producer.assert_called_once_with(f.frame)
            additions = F.inventory([before, after, f.frame / "msrv-capture.json", f.frame / "acceptance.json",
                                     f.frame / "raw-metadata-seal.json", f.path / "startup-ready-receipt.json"])
            self.assertEqual(final, {**frozen, **additions})
            self.assert_git_closed(f, final)

    def test_state_verify_actual_join_retains_frame_and_authentication(self):
        class DownstreamCompilerUnitBoundary(Exception):
            pass

        for kind in ("unchanged", "raw", "target"):
            with self.subTest(kind=kind), self.outer_unit() as f:
                F.dump(f.frame / "msrv-plan.json", f.plan)
                raw = self.raw(f, accepted=False)
                frozen = Acceptance.complete_freeze(f.frame, f.bound)
                sources, ancillary, files, checksums = C.plan_source_observations(f.plan, frozen, frame=f.frame)
                child = f.path / "join-child"
                child.mkdir()
                capture = {"schema": "kle-sdk-msrv-capture-v1", "binding": f.bound,
                           "plan_sha256": F.canonical(f.plan), "completed": True, "exit_code": 0,
                           "sources": sources, "ancillary_sources": ancillary, "checksum_observations": checksums,
                           "files_before": {**frozen, **files}, "files_after": {**frozen, **files},
                           "child": {"path": str(child), "created_empty": True, "exclusive": True, "owned": True},
                           "cwd": str(f.path), "stdout": raw["stdout"], "stderr": raw["stderr"]}
                # Stateの通常pre/post hash検査を通してから、実joinのGit再導出で拒否させる。
                if kind != "unchanged":
                    reason = self.mutate(f, kind)
                    capture["files_before"] = F.inventory(capture["files_before"])
                    capture["files_after"] = dict(capture["files_before"])
                with patch.object(State.P, "validate"), patch.object(J, "toolchain"), patch.object(
                        J.M, "jsonl", side_effect=DownstreamCompilerUnitBoundary("after actual source joins")):
                    if kind == "unchanged":
                        with self.assertRaises(DownstreamCompilerUnitBoundary):
                            State.verify(raw, f.plan, capture, f.bound, frame=f.frame)
                    else:
                        result = State.verify(raw, f.plan, capture, f.bound, frame=f.frame)
                        self.assertEqual(result["state"], "pending")
                        self.assertEqual(result["errors"], [reason.removeprefix("^").removesuffix("$")])

    def registry_units(self, f):
        home = f.path / "unit-home"
        root = home / ".cargo/registry/src/unit/tiny-1.0.0"
        root.mkdir(parents=True)
        members = {"Cargo.toml": b"[package]\nname='tiny'\nversion='1.0.0'\n", "lib.rs": b"pub fn tiny() {}\n"}
        archive = home / ".cargo/registry/cache/unit/tiny-1.0.0.crate"
        archive.parent.mkdir(parents=True)
        with tarfile.open(archive, "w:gz") as stream:
            for name, raw in members.items():
                (root / name).write_bytes(raw)
                entry = tarfile.TarInfo("tiny-1.0.0/" + name)
                entry.size = len(raw)
                stream.addfile(entry, io.BytesIO(raw))
        units = [{"package_id": "unit-registry-" + str(i), "name": "tiny", "version": "1.0.0",
                  "source": J.E.REGISTRY, "manifest_path": str(root / "Cargo.toml"),
                  "target": {"src_path": str(root / "lib.rs")}, "checksum": F.sha(archive)} for i in range(75)]
        return home, units, F.inventory([archive, *(root / n for n in members)])

    def test_capture_actual_pre_post_calls_reject_mutation(self):
        for phase in ("pre", "post"):
            for kind in ("raw", "target"):
                with self.subTest(phase=phase, kind=kind), self.outer_unit() as f:
                    home, units, registry_files = self.registry_units(f)
                    f.plan["units"] = units
                    F.dump(f.frame / "msrv-plan.json", f.plan)
                    self.raw(f, accepted=False)
                    frozen = {**Acceptance.complete_freeze(f.frame, f.bound), **registry_files}
                    tool_bin = f.path / "unit-toolchain"
                    tool_bin.mkdir()
                    for name in ("cargo", "rustc"):
                        F.write(tool_bin / name, b"outer unit toolchain; never executed\n")
                    tools = {name: F.descriptor(tool_bin / name) for name in ("cargo", "rustc")}
                    child = f.path / "unit-child"
                    child.mkdir()
                    session = SimpleNamespace(identity={"unit": "outer guard only"},
                        checkpoint=lambda phase: None, freeze=lambda: F.inventory(frozen),
                        child_nonce=lambda: "unit-nonce", process_files={}, guard_files={})
                    def toolchain(*args):
                        if phase == "pre":
                            self.mutate(f, kind)
                        return tools, {}, {}
                    def observe(*args):
                        if phase == "post":
                            self.mutate(f, kind)
                        return {"stdout": F.descriptor(f.rawdir / "stdout")}
                    with ExitStack() as stack:
                        for owner, name, kwargs in (
                            (C, "HOME", {"new": home}),
                            (C, "TOOL_BIN", {"new": tool_bin}),
                            (C, "consumer_paths", {"return_value": []}),
                            (C, "reject_configs", {}),
                            (C, "child_environment", {"return_value": ({}, {})}),
                            (C, "create_child", {"return_value": {"path": str(child)}}),
                            (Capture, "_GuardSession", {"return_value": session}),
                            (Capture, "_toolchain", {"side_effect": toolchain}),
                            (Capture, "_observe", {"side_effect": observe}),
                            (Capture, "_artifact_observations", {"return_value": ({}, set())}),
                        ):
                            stack.enter_context(patch.object(owner, name, **kwargs))
                        reason = ("^alias live identity/raw Git blob mismatch$" if kind == "raw" else
                                  "^pinned Git blob/source or executable mode mismatch$")
                        with self.assertRaisesRegex(ValueError, reason):
                            Capture._capture(f.frame, object())

    def test_run_raw_accepted_without_capture_still_authenticates(self):
        for kind in ("unchanged", "raw", "target"):
            with self.subTest(kind=kind), self.outer_unit() as f:
                f.plan["unknown_msrv"] = []
                (f.frame / "msrv-source-seal.json").rename(f.path / "initial-source-seal.json")
                def bootstrap(frame, *, _alias=False):
                    self.assertTrue(_alias)
                    return Acceptance.check_frame(frame)
                def run_raw(frame, bound):
                    self.assertEqual(bound, f.bound)
                    raw = self.raw(f, accepted=True)
                    if kind != "unchanged":
                        self.mutate(f, kind)
                    return raw
                real_verify = State.verify
                def verify(raw, plan, capture, bound, *, frame):
                    self.assertEqual(frame, f.frame)
                    self.assertIsNone(capture)
                    return real_verify(raw, plan, capture, bound, frame=frame)
                with patch.object(Acceptance, "bootstrap_collect", side_effect=bootstrap), patch.object(
                        Acceptance, "derive_plan", return_value=f.plan), patch.object(
                        Acceptance, "run_raw", side_effect=run_raw), patch.object(
                        Acceptance, "raw_argv", return_value=["unit-raw-audit"]), patch.object(
                        State.P, "validate"), patch.object(State, "verify", side_effect=verify), patch.object(
                        Capture, "capture", side_effect=AssertionError("raw accepted must not capture")) as producer:
                    if kind == "unchanged":
                        self.assertEqual(Acceptance.run(f.frame), 0)
                        self.assert_git_closed(f, Acceptance.final_files(f.frame))
                        self.assertEqual(F.load(f.frame / "acceptance.json")["state"], "accepted")
                        self.assertFalse((f.frame / "msrv-capture.json").exists())
                    else:
                        reason = ("^alias live identity/raw Git blob mismatch$" if kind == "raw" else
                                  "^pinned Git blob/source or executable mode mismatch$")
                        with self.assertRaisesRegex(ValueError, reason):
                            Acceptance.run(f.frame)
                    producer.assert_not_called()
