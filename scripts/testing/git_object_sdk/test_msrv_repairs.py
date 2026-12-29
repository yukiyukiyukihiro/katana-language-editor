"""Additional synthetic positive/negative regressions; no compiler execution."""
from copy import deepcopy
from pathlib import Path
import unittest

from .prefixedsupport import msrv_repair_cases as cases, msrv_repair_ancillary as ancillary
from .prefixedsupport import msrv_repair_sources as sources
from .prefixedsupport.msrv_repair_inputs import checksum_state
from .test_msrv_verifier import E


class RepairTests(unittest.TestCase):
    setUp = cases.setUp
    accepted = cases.accepted
    pending = cases.pending

    def test_empty_encoded_flags_normal_cargo_positive(self):
        cases.empty_encoded_flags_normal_cargo_positive(self)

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
        cases.relative_workspace_consumer_positive_preserves_original(self)
    def test_wrong_observed_cwd_negative(self):
        cases.wrong_observed_cwd_negative(self)
    def test_missing_observed_cwd_negative(self):
        cases.missing_observed_cwd_negative(self)

    def test_relative_escape_and_traversal_negative(self):
        for value in ("../registry/sample-lib-1.0.0/src/lib.rs", "tools/../tools/katana-parity-check/src/main.rs"):
            with self.subTest(value=value):
                self.f.invocations[-1][1][3] = value
                self.pending()
    def test_relative_source_symlink_negative(self):
        cases.relative_source_symlink_negative(self)
    def test_multiple_relative_inputs_negative(self):
        cases.multiple_relative_inputs_negative(self)
    def test_test_without_crate_type_positive(self):
        cases.test_without_crate_type_positive(self)
    def test_consumer_test_without_crate_type_positive(self):
        cases.consumer_test_without_crate_type_positive(self)
    def test_test_cannot_replace_required_normal_library(self):
        cases.test_cannot_replace_required_normal_library(self)
    def test_test_cannot_replace_required_normal_consumer(self):
        cases.test_cannot_replace_required_normal_consumer(self)
    def test_normal_without_crate_type_negative(self):
        cases.normal_without_crate_type_negative(self)
    def test_uncatalogued_test_negative(self):
        cases.uncatalogued_test_negative(self)
    def test_test_wrong_output_negative(self):
        cases.test_wrong_output_negative(self)
    def test_non_sdk_registry_buildscript_positive(self):
        ancillary.non_sdk_registry_buildscript_positive(self)
    def test_non_sdk_local_buildscript_positive(self):
        ancillary.non_sdk_local_buildscript_positive(self)
    def test_non_sdk_git_buildscript_positive(self):
        ancillary.non_sdk_git_buildscript_positive(self)
    def test_non_sdk_git_missing_source_before_negative(self):
        ancillary.non_sdk_git_missing_source_before_negative(self)
    def test_non_sdk_git_incomplete_full_inventory_negative(self):
        ancillary.non_sdk_git_incomplete_full_inventory_negative(self)
    def test_non_sdk_git_extra_source_negative(self):
        ancillary.non_sdk_git_extra_source_negative(self)
    def test_non_sdk_git_source_symlink_negative(self):
        ancillary.non_sdk_git_source_symlink_negative(self)
    def test_non_sdk_git_changed_source_even_resealed_negative(self):
        ancillary.non_sdk_git_changed_source_even_resealed_negative(self)
    def test_non_sdk_git_wrong_source_seal_negative(self):
        ancillary.non_sdk_git_wrong_source_seal_negative(self)
    def test_ancillary_same_name_different_source_negative(self):
        ancillary.ancillary_same_name_different_source_negative(self)
    def test_non_sdk_wrong_source_negative(self):
        ancillary.non_sdk_wrong_source_negative(self)
    def test_non_sdk_wrong_context_negative(self):
        ancillary.non_sdk_wrong_context_negative(self)
    def test_non_sdk_copy_wrong_hash_negative(self):
        ancillary.non_sdk_copy_wrong_hash_negative(self)
    def test_non_sdk_wrong_outdir_negative(self):
        ancillary.non_sdk_wrong_outdir_negative(self)
    def test_non_sdk_wrong_execution_env_negative(self):
        ancillary.non_sdk_wrong_execution_env_negative(self)
    def test_non_sdk_missing_source_before_negative(self):
        ancillary.non_sdk_missing_source_before_negative(self)
    def test_non_sdk_mutated_source_even_resealed_after_negative(self):
        ancillary.non_sdk_mutated_source_even_resealed_after_negative(self)
    def test_non_sdk_wrong_features_negative(self):
        ancillary.non_sdk_wrong_features_negative(self)
    def test_non_sdk_fresh_negative(self):
        ancillary.non_sdk_fresh_negative(self)
    def test_non_sdk_missing_run_negative(self):
        ancillary.non_sdk_missing_run_negative(self)
    def test_non_sdk_missing_output_message_negative(self):
        ancillary.non_sdk_missing_output_message_negative(self)
    def test_non_sdk_duplicate_artifact_negative(self):
        ancillary.non_sdk_duplicate_artifact_negative(self)
    def test_non_sdk_missing_catalog_negative(self):
        ancillary.non_sdk_missing_catalog_negative(self)
    def test_unmatched_rustc_negative(self):
        ancillary.unmatched_rustc_negative(self)
    def test_unmatched_build_message_negative(self):
        ancillary.unmatched_build_message_negative(self)
    def test_unobserved_catalog_adds_no_compile_obligation(self):
        ancillary.unobserved_catalog_adds_no_compile_obligation(self)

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
    absent = sources.absent

    def test_required_checksum_physical_absence_positive(self):
        sources.required_checksum_physical_absence_positive(self)
    def test_ancillary_checksum_physical_absence_positive(self):
        sources.ancillary_checksum_physical_absence_positive(self)
    def test_checksum_absence_not_synthesized(self):
        sources.checksum_absence_not_synthesized(self)
    def test_checksum_absent_to_present_negative(self):
        sources.checksum_absent_to_present_negative(self)
    def test_checksum_present_to_absent_negative(self):
        sources.checksum_present_to_absent_negative(self)
    def test_checksum_mismatching_beforeafter_negative(self):
        sources.checksum_mismatching_beforeafter_negative(self)
    def test_checksum_absence_dangling_symlink_negative(self):
        sources.checksum_absence_dangling_symlink_negative(self)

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
        sources.checksum_missing_observation_negative(self)
    def test_checksum_extra_observation_negative(self):
        sources.checksum_extra_observation_negative(self)
    def test_absent_checksum_still_requires_archive_and_all_source_hashes(self):
        sources.absent_checksum_still_requires_archive_and_all_source_hashes(self)
    def test_ancillary_absent_checksum_still_requires_full_archive(self):
        sources.ancillary_absent_checksum_still_requires_full_archive(self)

class CatalogDerivationTests(unittest.TestCase):
    def test_real_saved_graph_required75_none11_unchanged(self):
        sources.real_saved_graph_required75_none11_unchanged(self)
    def test_saved_graph_catalog_separate_from_required(self):
        sources.saved_graph_catalog_separate_from_required(self)
