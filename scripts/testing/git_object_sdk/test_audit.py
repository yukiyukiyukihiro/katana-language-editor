"""Disk-backed synthetic audit units; not SDK IT/E2E or real controller proof."""

import unittest

from .prefixedsupport import audit_fixture_build as build, audit_fixture_seal as fixture
from .prefixedsupport import audit_test_graph as graph, audit_test_features as features
from .prefixedsupport import audit_test_metadata as metadata, audit_test_files as files


class FixedSdkAuditTests(unittest.TestCase):
    setUp = build.setUp
    package = build.package
    node = build.node
    seal = fixture.seal
    change_json = fixture.change_json
    reseal_cfg_target = fixture.reseal_cfg_target
    reject = fixture.reject

    def test_fixed_saved_input_control_passes_without_running_sdk(self):
        graph.fixed_saved_input_control_passes_without_running_sdk(self)

    def test_f1_lock_identity_omitted_from_metadata_rejected(self):
        graph.f1_lock_identity_omitted_from_metadata_rejected(self)

    def test_f1_metadata_identity_not_in_lock_rejected(self):
        graph.f1_metadata_identity_not_in_lock_rejected(self)

    def test_f1_before_sdk_checksum_must_match_historical_published_identity(self):
        graph.f1_before_sdk_checksum_must_match_historical_published_identity(self)

    def test_f1_fabricated_id_rejected(self):
        graph.f1_fabricated_id_rejected(self)

    def test_f1_normal_sdk_alias_must_match_declaration(self):
        graph.f1_normal_sdk_alias_must_match_declaration(self)

    def test_f1_root_sdk_cannot_become_optional_in_metadata(self):
        graph.f1_root_sdk_cannot_become_optional_in_metadata(self)

    def test_f1_dangling_edge_rejected(self):
        graph.f1_dangling_edge_rejected(self)

    def test_f1_sdk_lock_command_edge_hidden_from_metadata_rejected(self):
        graph.f1_sdk_lock_command_edge_hidden_from_metadata_rejected(self)

    def test_f1_omitted_required_sdk_normal_edge_rejected(self):
        graph.f1_omitted_required_sdk_normal_edge_rejected(self)

    def test_f1_normal_edge_absent_from_lock_rejected(self):
        graph.f1_normal_edge_absent_from_lock_rejected(self)

    def test_f1_normal_edge_disguised_as_dev_rejected(self):
        graph.f1_normal_edge_disguised_as_dev_rejected(self)

    def test_f1_generation_wrong_metadata_hash_rejected(self):
        graph.f1_generation_wrong_metadata_hash_rejected(self)

    def test_f1_generation_unlocked_command_rejected(self):
        graph.f1_generation_unlocked_command_rejected(self)

    def test_f1_generation_wrong_target_rejected(self):
        graph.f1_generation_wrong_target_rejected(self)

    def test_f1_generation_nonzero_exit_rejected(self):
        graph.f1_generation_nonzero_exit_rejected(self)

    def test_f1_generation_other_frame_rejected(self):
        graph.f1_generation_other_frame_rejected(self)

    def test_f2_root_sha1_but_resolved_sha256_rejected(self):
        features.f2_root_sha1_but_resolved_sha256_rejected(self)

    def test_f2_other_path_resolved_sha256_with_sha2_edge_rejected(self):
        features.f2_other_path_resolved_sha256_with_sha2_edge_rejected(self)

    def test_f2_sirocco_backend_union_rejected(self):
        features.f2_sirocco_backend_union_rejected(self)

    def test_f2_pack_generate_streaming_cache_rejected(self):
        for feature in ("generate", "streaming-input", "pack-cache-lru-static", "parallel"):
            with self.subTest(feature=feature):
                features.f2_pack_generate_streaming_cache_rejected(self, feature)

    def test_f2_signature_command_feature_rejected(self):
        features.f2_signature_command_feature_rejected(self)

    def test_f2_empty_hash_default_feature_is_not_blanket_denied(self):
        features.f2_empty_hash_default_feature_is_not_blanket_denied(self)

    def test_f2_backend_checksum_disable_feature_rejected(self):
        features.f2_backend_checksum_disable_feature_rejected(self)

    def test_f2_backend_required_allocator_features_are_preserved(self):
        features.f2_backend_required_allocator_features_are_preserved(self)

    def test_f1_arbitrary_migrated_record_field_rejected(self):
        features.f1_arbitrary_migrated_record_field_rejected(self)

    def test_f5_duplicate_metadata_package_id_both_orders_rejected(self):
        for first in (True, False):
            with self.subTest(first=first):
                features.f5_duplicate_metadata_package_id_both_orders_rejected(self, first)

    def test_f5_duplicate_node_id_rejected(self):
        for first in (True, False):
            with self.subTest(first=first):
                features.f5_duplicate_node_id_rejected(self, first)

    def test_f5_duplicate_receipt_key_same_or_conflicting_both_orders(self):
        for raw in ('{"key":null,"key":"value"}', '{"key":"value","key":null}', '{"key":1,"key":1}', '{"nested":{"key":1,"key":1}}'):
            with self.subTest(raw=raw):
                features.f5_duplicate_receipt_key_same_or_conflicting_both_orders(self, raw)

    def test_f5_raw_duplicate_receipt_rejected_by_disk_entry(self):
        features.f5_raw_duplicate_receipt_rejected_by_disk_entry(self)

    def test_f5_raw_duplicate_metadata_resolve_rejected(self):
        features.f5_raw_duplicate_metadata_resolve_rejected(self)

    def test_f5_duplicate_sparse_record_rejected(self):
        features.f5_duplicate_sparse_record_rejected(self)

    def test_f5_sparse_duplicate_json_key_rejected(self):
        features.f5_sparse_duplicate_json_key_rejected(self)

    def test_f6_metadata_malformed_and_patch_above_msrv_rejected(self):
        for value in ("", "1.88garbage", "1.95.1", 195, True, "01.95", "1.95.0-beta"):
            with self.subTest(value=value):
                metadata.f6_metadata_malformed_and_patch_above_msrv_rejected(self, value)

    def test_f6_sparse_malformed_and_patch_above_msrv_rejected(self):
        for value in ("", "1.88garbage", "1.95.1", [], "1.95.0-beta"):
            with self.subTest(value=value):
                metadata.f6_sparse_malformed_and_patch_above_msrv_rejected(self, value)

    def test_f6_full_msrv_boundary_forms_pass(self):
        for value in ("1.95", "1.95.0"):
            with self.subTest(value=value):
                metadata.f6_full_msrv_boundary_forms_pass(self, value)

    def test_f6_sparse_boundary_forms_use_the_same_three_component_parser(self):
        path = self.work / "boundary-sparse.jsonl"
        for value in ("1.95", "1.95.0"):
            with self.subTest(value=value):
                metadata.f6_sparse_boundary_forms_use_the_same_three_component_parser(self, path, value)

    def test_f5_duplicate_contract_and_registry_nested_keys_are_not_last_wins(self):
        for raw in ('{"sdk":{"x":1,"x":1}}', '{"gix-hash":{"archive":"old","archive":"new"}}'):
            with self.subTest(raw=raw):
                metadata.f5_duplicate_contract_and_registry_nested_keys_are_not_last_wins(self, raw)

    def test_f6_unknown_msrv_remains_pending(self):
        metadata.f6_unknown_msrv_remains_pending(self)

    def test_f6_sparse_unknown_msrv_is_pending_not_malformed(self):
        metadata.f6_sparse_unknown_msrv_is_pending_not_malformed(self)

    def test_f7_contract_cannot_be_selected_from_cli(self):
        files.f7_contract_cannot_be_selected_from_cli(self)

    def test_f8_report_input_collision_preserves_input(self):
        files.f8_report_input_collision_preserves_input(self)

    def test_f8_existing_report_not_overwritten(self):
        files.f8_existing_report_not_overwritten(self)

    def test_f8_symlink_report_preserves_target(self):
        files.f8_symlink_report_preserves_target(self)

    def test_f8_hardlink_report_preserves_target(self):
        files.f8_hardlink_report_preserves_target(self)

    def test_f8_absolute_or_parent_report_rejected(self):
        for case in ("absolute", "parent", "nested"):
            with self.subTest(case=case):
                files.f8_absolute_or_parent_report_rejected(self, case)

    def test_f8_frame_symlink_rejected(self):
        files.f8_frame_symlink_rejected(self)

    def test_f8_input_changed_before_finalize_is_not_pass(self):
        files.f8_input_changed_before_finalize_is_not_pass(self)

    def test_baseline_old_kuc_not_used_for_new_kuc(self):
        files.baseline_old_kuc_not_used_for_new_kuc(self)

    def test_protected_kuc_checksum_change_rejected(self):
        files.protected_kuc_checksum_change_rejected(self)

    def test_source17_changed_even_if_resealed_is_rejected(self):
        files.source17_changed_even_if_resealed_is_rejected(self)

    def test_unsealed_baseline_rejected(self):
        files.unsealed_baseline_rejected(self)
