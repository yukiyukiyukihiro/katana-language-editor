"""R2 boundary units; outer frame doubles are NOT full SDK/native acceptance."""

import hashlib
import inspect
import json
from pathlib import Path
import tempfile
import unittest
from . import acceptance as Acceptance, audit, contract
from . import msrv_capture_context as C, msrv_capture_io as IO
from . import msrv_files as F
from . import msrv_git_verify as V, msrv_join as J, msrv_state as State
from .prefixedsupport.normal_entry_fixtures import module_fixture
from .test_git_alias_proof import reviewed_fixtures
from .prefixedsupport.reviewed_sources import verified_sources
from .alias_join_fixture import AliasJoinFixture
from .alias_join_contract import AliasJoinContract, PORTABLE
from .alias_edge_fixture import AliasEdgeFixture
from .alias_edge_contract import AliasEdgeContract


def setUpModule():
    global RUN
    RUN = module_fixture(__file__).run


def classify(identifier):
    return "sdk-git-alias-join-portable" if identifier.rsplit(".", 1)[-1] in PORTABLE else "sdk-git-alias-join-real"


class AliasJoinTests(AliasJoinFixture, AliasJoinContract, unittest.TestCase):
    def scratch(self):
        return RUN / "scratch"

    def test_source_observation_four_tuple_and_v2_git_variant(self):
        self.assert_source_observation_four_tuple_and_v2_git_variant()

    def test_package_root_is_not_checkout_and_external_files_have_no_parent_keys(self):
        self.assert_package_root_is_not_checkout_and_external_files_have_no_parent_keys()

    def test_existing_files_maps_remain_strict_regular(self):
        with tempfile.TemporaryDirectory() as directory:
            manifest, source, frozen = self.make_inputs(directory)
            for phase in ("freeze", "before", "after", "final"):
                with self.subTest(phase=phase):
                    self.assertEqual(F.inventory(frozen), frozen)
                    self.assertEqual({p: IO.sha(p) for p in frozen}, frozen)
            self.assert_frozen_files(manifest, source, frozen)
        self.assertIn("values.update(input_map(frame", inspect.getsource(Acceptance.complete_freeze))
        self.assertIn("complete_freeze(frame", inspect.getsource(Acceptance.final_files))

    def test_serialization_adds_no_generic_receipt_recursion_edge(self):
        value = self.alias_payload()
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for phase in ("source-preflight", "capture"):
                with self.subTest(phase=phase):
                    self.assert_no_recursion(root, phase, value)
            bad = {**value, "proof": {"path": str(root / "missing"), "sha256": "0" * 64}}
            with self.assertRaises((ValueError, OSError)):
                IO.receipt_files(bad, root)

    def test_missing_required_target_or_alias_artifact_freeze_rejected(self):
        for missing in ("target", "proof", "admin", "alias_record"):
            with self.subTest(missing=missing):
                self.assert_missing_artifact(missing)

    def test_ancillary_join_rederives_proof_not_submitted_expected_facts(self):
        for case in ("target_and_seals", "admitted", "resolver_passed"):
            with self.subTest(case=case):
                self.assert_rederived_proof(case)

    def test_production_uses_fixed_v2_entries_no_legacy_fallback(self):
        self.assert_fixed_entries()
        for function in (C.plan_source_observations, J.join, J.ancillary_sources, State.verify):
            with self.subTest(function=function.__name__):
                parameter = inspect.signature(function).parameters["frame"]
                self.assertEqual(parameter.kind, inspect.Parameter.KEYWORD_ONLY)
                self.assertIsNone(parameter.default)
        self.assert_projection_boundary()
        for filename, schema in (("git-source-proof.json", "kle-sdk-git-objects-v1"), ("git-source-admin.json", "kle-sdk-git-admin-v1")):
            with self.subTest(filename=filename):
                self.assert_no_legacy_schema(filename, schema)

    def test_alias_and_target_rechecked_before_after_and_final(self):
        for mutation in ("raw", "target"):
            for phase in ("pre", "post", "final"):
                with self.subTest(mutation=mutation, phase=phase):
                    self.assert_rechecked(mutation, phase)
        self.assert_order()

    def test_old_plan_capture_receipt_and_registry_contracts_unchanged(self):
        root = Path(__file__).resolve().parents[3]
        before = {row['path']: row['sha256'] for row in reviewed_fixtures(root)['original164']}
        preserved = ("audit.py", "contract.py", "msrv_adapter.py", "msrv_files.py", "msrv_capture_io.py", "msrv_git.py", "msrv_plan.py", "msrv_messages.py")
        for name in preserved:
            with self.subTest(name=name):
                relative = "scripts/testing/git_object_sdk/" + name
                raw, _ = verified_sources(root / relative, before[relative])
                self.assertEqual(hashlib.sha256(raw).hexdigest(), before[relative])
        self.assert_contract_ownership(root, before)

    def test_normal_required_pairs_and_subtests_complete(self):
        from runner_platform import normal_unit as N
        from runner_platform.common import InventoryError
        ids, portable, real, submitted = self.reviewed_cases()
        for identifier in ids:
            with self.subTest(source_id=identifier):
                self.assert_case_os(submitted, identifier)
        self.assertEqual(sum(len(submitted[i]["required_os"]) for i in ids), 52)
        additional = self.additional_cases(submitted, ids)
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
        self.assert_pair_ownership()


class AliasCallEdgeRegressionTests(AliasEdgeFixture, AliasEdgeContract, unittest.TestCase):
    def scratch(self):
        return RUN / "scratch"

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
            local = self.checked_frame(f)
            authenticated = self.assert_git_closed(f, local)
            frozen = Acceptance.complete_freeze(f.frame, f.bound)
            self.assert_git_closed(f, frozen)
            final = self.final_frame(f, frozen, local)
            self.assert_git_closed(f, final)
            self.assert_additions(f, frozen, final)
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
                self.assert_final_files(f, kind)

    def test_final_files_keeps_capture_before_and_after_members(self):
        with self.outer_unit() as f:
            final = self.capture_final_files(f)
            self.assert_git_closed(f, final)

    def test_state_verify_actual_join_retains_frame_and_authentication(self):
        for kind in ("unchanged", "raw", "target"):
            with self.subTest(kind=kind), self.outer_unit() as f:
                self.assert_state_join(f, kind)

    def test_capture_actual_pre_post_calls_reject_mutation(self):
        for phase in ("pre", "post"):
            for kind in ("raw", "target"):
                with self.subTest(phase=phase, kind=kind), self.outer_unit() as f:
                    self.assert_capture_mutation(f, phase, kind)

    def test_run_raw_accepted_without_capture_still_authenticates(self):
        for kind in ("unchanged", "raw", "target"):
            with self.subTest(kind=kind), self.outer_unit() as f:
                with self.raw_attempt(f, kind) as producer:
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
