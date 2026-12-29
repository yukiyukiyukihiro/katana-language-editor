"""Synthetic finite regression tests; real files and small Python children only."""

import copy
import json
from pathlib import Path
import tempfile
import unittest

from . import msrv_capture_context as C
from . import msrv_capture_io as IO
from .prefixedsupport import producer_process as process
from .prefixedsupport import producer_archive as archive_cases
from .prefixedsupport import producer_source as source
from .prefixedsupport import producer_receipt as receipts
from .prefixedsupport import producer_verifier as verifier_cases


class RepairTests(unittest.TestCase):
    def setUp(self):
        scratch = Path(__file__).resolve().parents[3] / "tmp/acceptance/sdk-msrv-producer-normal-unit-port-20261023/scratch"
        scratch.mkdir(parents=True, exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(dir=scratch)
        self.root = Path(self.temp.name).resolve()

    def tearDown(self):
        self.temp.cleanup()

    registry = archive_cases.registry
    resource = receipts.resource
    session = receipts.session

    def test_tree_walk_error_callback_rejects_oserror(self):
        process.tree_walk_error_callback_rejects_oserror(self)

    def test_spawned_checkpoint_failure_persists_direct_reap_evidence(self):
        process.spawned_checkpoint_failure_persists_direct_reap_evidence(self)

    def test_getpgid_oserror_preserves_failure_provenance_and_reaps_child(self):
        process.getpgid_oserror_preserves_failure_provenance_and_reaps_child(self)

    def test_checksum_absent_archive_matches(self):
        archive_cases.checksum_absent_archive_matches(self)

    def test_optional_checksum_present_strict_and_change(self):
        archive_cases.optional_checksum_present_strict_and_change(self)

    def test_extra_extracted_file_rejected(self):
        archive_cases.extra_extracted_file_rejected(self)

    def test_missing_extracted_file_rejected(self):
        archive_cases.missing_extracted_file_rejected(self)

    def test_source_hash_change_rejected(self):
        archive_cases.source_hash_change_rejected(self)

    def test_archive_hash_change_rejected(self):
        archive_cases.archive_hash_change_rejected(self)

    def test_checksum_symlink_is_not_absence(self):
        archive_cases.checksum_symlink_is_not_absence(self)

    def test_checksum_malformed_extra_or_missing_key_rejected(self):
        root, archive, unit = self.registry()
        inventory, _ = C.registry_inventory(root, archive, unit["checksum"])
        for value in ("{", json.dumps({"files": inventory}),
                      json.dumps({"files": inventory, "package": unit["checksum"], "extra": 1}),
                      json.dumps({"files": {}, "package": unit["checksum"]})):
            (root / ".cargo-checksum.json").write_text(value)
            with self.subTest(value=value), self.assertRaises(ValueError):
                C.registry_inventory(root, archive, unit["checksum"])

    def test_ancillary_registry_separate_before_after_and_required_unchanged(self):
        source.ancillary_registry_separate_before_after_and_required_unchanged(self)

    def test_ancillary_local_requires_full_freeze_and_correct_seal(self):
        source.ancillary_local_requires_full_freeze_and_correct_seal(self)

    def test_ps_old_start_new_end_and_reverse_rejected(self):
        now = 10 * 10 ** 9
        IO.process_freshness({"started_ns": now - 2 * 10 ** 9, "finished_ns": now}, now)
        for start, end in ((now - 3 * 10 ** 9, now), (now - 1, now - 2), (now, now + 1),
                           (now - 4 * 10 ** 9, now - 3 * 10 ** 9), (True, now), (-1, now)):
            with self.subTest(start=start, end=end), self.assertRaises(ValueError):
                IO.process_freshness({"started_ns": start, "finished_ns": end}, now)

    def test_resource_all_receipts_and_raw_retained(self):
        receipts.resource_all_receipts_and_raw_retained(self)

    def test_resource_missing_receipt_rejected(self):
        receipts.resource_missing_receipt_rejected(self)

    def test_resource_missing_initial_latest_foreign_rejected(self):
        observed, receipt = self.resource()
        for key in ("initial_sample", "latest_sample", "foreign_observation"):
            bad = {k: v for k, v in receipt.items() if k != key}
            path = self.root / (key + ".json")
            IO.exclusive_json(path, bad)
            with self.subTest(key=key), self.assertRaises(KeyError):
                self.session().retain_resource({**observed, "resource_receipt": IO.descriptor(path)})

    def test_resource_missing_raw_rejected(self):
        receipts.resource_missing_raw_rejected(self)

    def test_resource_changed_raw_or_identity_rejected(self):
        receipts.resource_changed_raw_or_identity_rejected(self)

    def test_resource_immutable_reuse_rejected(self):
        receipts.resource_immutable_reuse_rejected(self)

    def test_nonce_issuance_receipt_required_and_bound(self):
        nonce, path, adapter = receipts.issued_nonce(self)
        for bad in (nonce, {"nonce": nonce}, {"nonce": "b" * 32, "receipt": IO.descriptor(path)}):
            adapter.value = bad
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                self.session(adapter).child_nonce()

    def test_guard_policy_real_timeout_names(self):
        receipts.guard_policy_real_timeout_names(self)

    def test_checksum_present_to_absent_and_absent_to_present_are_distinct(self):
        archive_cases.checksum_present_to_absent_and_absent_to_present_are_distinct(self)

    def test_git_inventory_walk_error_is_rejected(self):
        source.git_inventory_walk_error_is_rejected(self)

    def test_git_ancillary_full_freeze_without_git_execution(self):
        root, frozen, plan = source.git_catalog(self)
        for change in ("wrong_revision", "wrong_seal", "missing_freeze", "sourcehash", "extra", "missing", "symlink"):
            bad, altered = source.changed_catalog(self, root, frozen, plan, change)
            with self.subTest(change=change), self.assertRaises(ValueError):
                C.plan_source_observations(bad, altered)
            if change == "extra":
                (root / "extra").rename(self.root / "removed-extra")
            elif change == "missing":
                (self.root / "removed-source").rename(root / "included.rs")

    def test_catalog_additional_required_target_source_must_be_in_archive(self):
        source.catalog_additional_required_target_source_must_be_in_archive(self)

    def test_archive_traversal_duplicate_and_symlink_rejected(self):
        root, archive, unit = self.registry()
        for kind in ("traversal", "duplicate", "symlink"):
            archive_cases.write_invalid(root, archive, kind)
            with self.subTest(kind=kind), self.assertRaises(ValueError):
                C.registry_inventory(root, archive, IO.sha(archive))

    def test_resource_nested_process_receipt_reaches_raw_and_missing_rejects(self):
        receipts.resource_nested_process_receipt_reaches_raw_and_missing_rejects(self)

    def test_receipt_descriptor_escape_and_missing_sha_rejected(self):
        receipts.receipt_descriptor_escape_and_missing_sha_rejected(self)

    def test_final_manifest_closure_and_missing_receipt_fail_closed(self):
        session, nonce_path = receipts.prepare_manifest(self)
        for key in (str(nonce_path), str(self.root / "raw")):
            saved = dict(session.guard_files)
            session.guard_files.pop(key)
            with self.subTest(key=key), self.assertRaises(ValueError):
                session.seal_evidence()
            session.guard_files = saved
        session.nonce_receipt = None
        with self.assertRaises(ValueError):
            session.seal_evidence()

    def test_confirmed_verifier_source_interface_registry_local_git(self):
        verifier, registry, plan, capture = verifier_cases.verified_sources(self)
        for missing in (registry["package_id"], "local", "git"):
            bad = copy.deepcopy(capture)
            bad["ancillary_sources"].pop(missing)
            with self.subTest(missing=missing), self.assertRaises(ValueError):
                verifier.ancillary_sources(plan, bad)

    def test_confirmed_verifier_checksum_interface_present_and_phase_negatives(self):
        verifier, observed, capture, path, unit, inventory = verifier_cases.verified_checksum(self)
        for value in ({"after": observed}, {"before": observed},
                      {"before": {"state": "absent"}, "after": observed},
                      {"before": observed, "after": {"state": "absent"}}):
            bad = copy.deepcopy(capture)
            bad["checksum_observations"][str(path)] = value
            with self.subTest(value=value), self.assertRaises(ValueError):
                verifier.checksum_observation(bad, path, unit["checksum"], inventory)


if __name__ == "__main__":
    unittest.main()
