"""Finite synthetic units and real temporary files; never compiler execution proof."""

from pathlib import Path
import tempfile
import unittest

from .prefixedsupport.msrv_fixtures import runtime_directory
from .test_msrv_verifier import CaptureFixture, REPO
from .prefixedsupport import msrv_verifier_outcome as outcome
from .prefixedsupport import msrv_verifier_identity as identity
from .prefixedsupport import msrv_verifier_consumer as consumer
from .prefixedsupport import msrv_verifier_integrity as integrity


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
        outcome.normal_synthetic_join_does_not_rewrite_raw(self)
    def test_no_capture_is_pending(self):
        outcome.no_capture_is_pending(self)
    def test_raw_pass_has_no_compile_claim(self):
        outcome.raw_pass_has_no_compile_claim(self)
    def test_raw_ordinary_error_cannot_be_rescued(self):
        outcome.raw_ordinary_error_cannot_be_rescued(self)
    def test_raw_partial_failure_cannot_be_rescued(self):
        outcome.raw_partial_failure_cannot_be_rescued(self)
    def test_raw_unknown_empty_exit1_is_not_permitted(self):
        outcome.raw_unknown_empty_exit1_is_not_permitted(self)
    def test_raw_exit2_cannot_be_rescued(self):
        outcome.raw_exit2_cannot_be_rescued(self)
    def test_raw_boolean_false_is_not_integer_exit(self):
        outcome.raw_boolean_false_is_not_integer_exit(self)
    def test_check_boolean_false_is_not_integer_exit(self):
        outcome.check_boolean_false_is_not_integer_exit(self)
    def test_nonmetadata_unknown_is_not_rescued(self):
        outcome.nonmetadata_unknown_is_not_rescued(self)
    def test_known_msrv_violation_is_not_rescued(self):
        outcome.known_msrv_violation_is_not_rescued(self)
    def test_changed_run_is_pending(self):
        outcome.changed_run_is_pending(self)
    def test_raw_wrong_run_is_failed(self):
        outcome.raw_wrong_run_is_failed(self)
    def test_wrong_plan_hash_is_pending(self):
        outcome.wrong_plan_hash_is_pending(self)
    def test_check_nonzero_even_success_message(self):
        outcome.check_nonzero_even_success_message(self)
    def test_fresh_cache_is_not_evidence(self):
        outcome.fresh_cache_is_not_evidence(self)
    def test_wrong_identity(self):
        identity.wrong_identity(self)
    def test_wrong_source_identity(self):
        identity.wrong_source_identity(self)
    def test_wrong_target_source(self):
        identity.wrong_target_source(self)
    def test_wrong_features(self):
        identity.wrong_features(self)
    def test_split_feature_union_not_joined(self):
        identity.split_feature_union_not_joined(self)
    def test_host_cannot_satisfy_target(self):
        identity.host_cannot_satisfy_target(self)
    def test_test_artifact_cannot_satisfy_library(self):
        identity.test_artifact_cannot_satisfy_library(self)
    def test_duplicate_artifact_is_ambiguous(self):
        identity.duplicate_artifact_is_ambiguous(self)
    def test_duplicate_invocation_is_ambiguous(self):
        identity.duplicate_invocation_is_ambiguous(self)
    def test_json_duplicate_rejected(self):
        identity.json_duplicate_rejected(self)
    def test_json_nonfinite_rejected(self):
        identity.json_nonfinite_rejected(self)
    def test_malformed_artifact_target_is_pending_not_exception(self):
        identity.malformed_artifact_target_is_pending_not_exception(self)
    def test_malformed_capture_is_pending_not_exception(self):
        identity.malformed_capture_is_pending_not_exception(self)
    def test_compiler_error_even_exit0_is_pending(self):
        identity.compiler_error_even_exit0_is_pending(self)
    def test_raw_json_duplicate_is_failed(self):
        identity.raw_json_duplicate_is_failed(self)
    def test_missing_required_output_is_pending(self):
        identity.missing_required_output_is_pending(self)
    def test_extracted_source_inventory_cannot_omit_file(self):
        identity.extracted_source_inventory_cannot_omit_file(self)
    def test_duplicate_plan_unit_is_failed(self):
        identity.duplicate_plan_unit_is_failed(self)
    def test_json_exponent_overflow_is_pending(self):
        identity.json_exponent_overflow_is_pending(self)
    def test_nonfinite_capture_field_is_pending(self):
        identity.nonfinite_capture_field_is_pending(self)
    def test_conflicting_native_cfg_is_pending(self):
        identity.conflicting_native_cfg_is_pending(self)
    def test_malformed_child_is_pending(self):
        identity.malformed_child_is_pending(self)
    def test_producer_observation_errors_are_pending(self):
        identity.producer_observation_errors_are_pending(self)
    def test_raw_report_contract_mismatch_is_failed(self):
        identity.raw_report_contract_mismatch_is_failed(self)
    def test_postflight_bound_freeze_changed_is_pending(self):
        identity.postflight_bound_freeze_changed_is_pending(self)
    def test_unknown_running_program_is_pending(self):
        identity.unknown_running_program_is_pending(self)
    def test_consumer_not_selected_is_failed(self):
        consumer.consumer_not_selected_is_failed(self)
    def test_consumer_normal_artifact_missing_is_pending(self):
        consumer.consumer_normal_artifact_missing_is_pending(self)
    def test_consumer_normal_invocation_missing_is_pending(self):
        consumer.consumer_normal_invocation_missing_is_pending(self)
    def test_consumer_test_only_cannot_substitute(self):
        consumer.consumer_test_only_cannot_substitute(self)
    def test_consumer_wrong_source_is_pending(self):
        consumer.consumer_wrong_source_is_pending(self)
    def test_consumer_wrong_features_is_pending(self):
        consumer.consumer_wrong_features_is_pending(self)
    def test_consumer_rustc_wrong_features_is_pending(self):
        consumer.consumer_rustc_wrong_features_is_pending(self)
    def test_consumer_local_source_preflight_required(self):
        consumer.consumer_local_source_preflight_required(self)
    def test_consumer_root_manifest_preflight_required(self):
        consumer.consumer_root_manifest_preflight_required(self)
    def test_consumer_manifest_preflight_required(self):
        consumer.consumer_manifest_preflight_required(self)
    def test_consumer_local_source_changed_is_pending(self):
        consumer.consumer_local_source_changed_is_pending(self)
    def test_consumer_source_seal_mismatch_is_failed(self):
        consumer.consumer_source_seal_mismatch_is_failed(self)
    def test_consumer_registry_archive_not_permitted(self):
        consumer.consumer_registry_archive_not_permitted(self)
    def test_nonfinal_build_finished_rejected(self):
        integrity.nonfinal_build_finished_rejected(self)
    def test_truncated_jsonl_rejected(self):
        integrity.truncated_jsonl_rejected(self)
    def test_raw_hash_mutation_rejected(self):
        integrity.raw_hash_mutation_rejected(self)
    def test_capture_hash_mutation_rejected(self):
        integrity.capture_hash_mutation_rejected(self)
    def test_output_replacement_rejected(self):
        integrity.output_replacement_rejected(self)
    def test_same_basename_elsewhere_not_output_join(self):
        integrity.same_basename_elsewhere_not_output_join(self)
    def test_source_mutation_even_resealed_after_is_rejected(self):
        integrity.source_mutation_even_resealed_after_is_rejected(self)
    def test_archive_checksum_replacement_rejected(self):
        integrity.archive_checksum_replacement_rejected(self)
    def test_symlink_output_rejected(self):
        integrity.symlink_output_rejected(self)
    def test_alternate_compiler_rejected(self):
        integrity.alternate_compiler_rejected(self)
    def test_other_compiler_version_rejected(self):
        integrity.other_compiler_version_rejected(self)
    def test_nonempty_child_not_rescued(self):
        integrity.nonempty_child_not_rescued(self)
    def test_arbitrary_check_flag_rejected(self):
        integrity.arbitrary_check_flag_rejected(self)
