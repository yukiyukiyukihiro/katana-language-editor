"""Own tiny loose-object Git repositories, real fixed cat-file, no cache/network."""

from pathlib import Path
import tempfile
import unittest

from . import msrv_files as F
from .prefixedsupport.normal_entry_fixtures import module_fixture
from .prefixedsupport import git_v2_setup as setup
from .prefixedsupport import git_v2_markers as markers
from .prefixedsupport import git_v2_sources as sources
from .prefixedsupport import git_v2_objects as objects
from .prefixedsupport import git_v2_collector as collector
from .prefixedsupport.git_v2_setup import git_fixture_identity


def setUpModule():
    global RUN
    RUN = module_fixture(__file__).run


def classify(identifier):
    name = identifier.rsplit(".", 1)[-1]
    if any(word in name for word in ("marker", "admin", "mode", "untracked")):
        return "git-admin-source-seal"
    if any(word in name for word in ("frame", "descriptor", "object", "schema", "blob", "lock", "ancestor")):
        return "git-authentication-negative"
    return "offline-bounded-collector"


class GitV2(unittest.TestCase):
    def setUp(self):
        self.path = Path(tempfile.mkdtemp(prefix=self._testMethodName + "-", dir=RUN / "scratch"))

    fixture = setup.fixture
    collect = setup.collect
    fixture_authority = setup.fixture_authority
    complete_verifier = setup.complete_verifier
    verify_complete = setup.verify_complete
    verify = setup.verify
    proof = setup.proof
    change_proof = setup.change_proof
    receipt = setup.receipt

    def test_production_fixed_entry_and_independent_verifier(self):
        self.fixture()
        inventory = self.collect()
        verified = self.verify()
        self.assertIn(str(self.manifest), verified)
        self.assertTrue(set(verified).issubset(inventory))
        self.assertEqual(self.receipt()["status"], "collected")
        for command in (self.frame / "git-object-proof/commands").glob("*/command.json"):
            row = F.load(command)
            self.assertEqual(row["argv"][0], str(git_fixture_identity()[0]))
            self.assertIn(row["kind"], ("commit", "tree"))
            self.assertLessEqual(row["finished_ns"], row["deadline_ns"])
            self.assertEqual(row["exit_code"], 0)
            self.assertEqual(F.receipt(row["stderr"]), b"")
        binary, expected_hash = git_fixture_identity()
        self.assertEqual(F.sha(binary), expected_hash)

    def test_marker_root_empty_added_to_source_set(self):
        markers.marker_root_empty_added_to_source_set(self)

    def test_marker_subpackage_checkout_root_separate(self):
        markers.marker_subpackage_checkout_root_separate(self)

    def test_marker_nonempty_rejected(self):
        markers.marker_nonempty_rejected(self)

    def test_marker_executable_rejected(self):
        markers.marker_executable_rejected(self)

    def test_marker_symlink_rejected(self):
        markers.marker_symlink_rejected(self)

    def test_marker_directory_rejected(self):
        markers.marker_directory_rejected(self)

    def test_marker_nested_untracked_not_exempt(self):
        markers.marker_nested_untracked_not_exempt(self)

    def test_marker_tracked_nonempty_ordinary_blob(self):
        markers.marker_tracked_nonempty_ordinary_blob(self)

    def test_marker_tracked_subpackage_and_root_admin_both(self):
        markers.marker_tracked_subpackage_and_root_admin_both(self)

    def test_marker_removed_post_collection(self):
        markers.marker_removed_post_collection(self)

    def test_marker_added_after_absence_seal(self):
        markers.marker_added_after_absence_seal(self)

    def test_marker_mode_changed_even_without_execute(self):
        markers.marker_mode_changed_even_without_execute(self)

    def test_admin_unknown_attribute_rejected(self):
        sources.admin_unknown_attribute_rejected(self)

    def test_admin_bool_size_not_integer_zero(self):
        sources.admin_bool_size_not_integer_zero(self)

    def test_unknown_untracked_file_rejected(self):
        sources.unknown_untracked_file_rejected(self)

    def test_blob_live_bytes_change_rejected(self):
        sources.blob_live_bytes_change_rejected(self)

    def test_mode_live_execute_bit_change_rejected(self):
        sources.mode_live_execute_bit_change_rejected(self)

    def test_mode_live_nonexecute_bit_source_seal(self):
        sources.mode_live_nonexecute_bit_source_seal(self)

    def test_mode_tracked_executable_success(self):
        sources.mode_tracked_executable_success(self)

    def test_descriptor_outside_current_frame_rejected(self):
        sources.descriptor_outside_current_frame_rejected(self)

    def test_descriptor_other_frame_rejected(self):
        sources.descriptor_other_frame_rejected(self)

    def test_descriptor_symlink_rejected(self):
        sources.descriptor_symlink_rejected(self)

    def test_object_raw_hash_tamper_rejected(self):
        objects.object_raw_hash_tamper_rejected(self)

    def test_object_oid_tamper_even_rehashed_descriptor(self):
        objects.object_oid_tamper_even_rehashed_descriptor(self)

    def test_object_missing_rejected(self):
        objects.object_missing_rejected(self)

    def test_ancestor_tree_missing_rejected(self):
        objects.ancestor_tree_missing_rejected(self)

    def test_schema_original_record_preserved(self):
        objects.schema_original_record_preserved(self)

    def test_lock_exact_identity_required(self):
        objects.lock_exact_identity_required(self)

    def test_ancestor_caller_path_not_trusted(self):
        objects.ancestor_caller_path_not_trusted(self)

    def test_unrelated_package_not_required(self):
        objects.unrelated_package_not_required(self)

    def test_receipt_self_success_not_verifier_input(self):
        objects.receipt_self_success_not_verifier_input(self)

    def test_missing_local_object_typed_pending_raw_preserved(self):
        objects.missing_local_object_typed_pending_raw_preserved(self)

    def test_expired_deadline_never_spawns(self):
        collector.expired_deadline_never_spawns(self)

    def test_stdout_bounded_before_object_admission(self):
        collector.stdout_bounded_before_object_admission(self)

    def test_fixture_injection_wrong_binary_pin_rejected(self):
        collector.fixture_injection_wrong_binary_pin_rejected(self)

    def test_fixture_injection_missing_binary_typed_pending(self):
        collector.fixture_injection_missing_binary_typed_pending(self)

    def test_object_type_and_size_authentication(self):
        collector.object_type_and_size_authentication(self)

    def test_fixture_injection_scope_not_production(self):
        collector.fixture_injection_scope_not_production(self)

    def test_external_object_alternates_pending_without_spawn(self):
        collector.external_object_alternates_pending_without_spawn(self)

    def test_exclusive_frame_reuse_rejected(self):
        collector.exclusive_frame_reuse_rejected(self)

    def test_unsafe_or_deep_package_path_rejected(self):
        collector.unsafe_or_deep_package_path_rejected(self)

    def test_tree_modes_and_duplicate_names_rejected(self):
        collector.tree_modes_and_duplicate_names_rejected(self)

    def test_environment_allowlist_disables_fetch_and_config(self):
        collector.environment_allowlist_disables_fetch_and_config(self)

    def test_cat_file_rejects_command_or_oid_injection(self):
        collector.cat_file_rejects_command_or_oid_injection(self)
