"""Retained tiny real-Git regressions and separately labelled pure HOST units."""

from pathlib import Path
import unittest

from .prefixedsupport import relevant_git_scope_fixtures as fixtures
from .prefixedsupport import relevant_git_checkout as checkout
from .prefixedsupport import relevant_git_objects as objects
from .prefixedsupport import relevant_git_guard as guard
from .prefixedsupport.relevant_git_repository import Repository, lock as fixture_lock

BASE = Path(__file__).resolve().parent
ROOT = BASE.parents[2]
DATA = BASE / 'prefixedsupport/resources/relevant-git-v1'


def setUpModule():
    global G, S, FIXTURES, OWN
    OWN, G, S = fixtures.open_modules(__file__)
    FIXTURES = Path(OWN.name)


def tearDownModule():
    OWN.cleanup()


def lock(sources, registry=True):
    return fixture_lock(G, sources, registry)


class RealGitFixtures(unittest.TestCase):
    """Actual /usr/bin/git; mutations confined to retained tiny own fixtures."""

    def setUp(self):
        self.repo = Repository(self, FIXTURES, G, S)

    def test_all_four_identities_and_registry_resvg_not_selected(self):
        checkout.all_four_identities_and_registry_resvg_not_selected(self, self.repo, G)

    def test_unrelated_source_and_directory_symlinks_never_opened(self):
        checkout.unrelated_source_and_directory_symlinks_never_opened(self, self.repo)

    def test_missing_selected_commit(self):
        checkout.missing_selected_commit(self.repo, G)

    def test_duplicate_selected_commit_rejected(self):
        checkout.duplicate_selected_commit_rejected(self.repo)

    def test_duplicate_cache_group_rejected(self):
        checkout.duplicate_cache_group_rejected(self.repo)

    def test_mutable_head_rejected(self):
        checkout.mutable_head_rejected(self.repo)

    def test_uncommitted_selected_source_tamper(self):
        checkout.uncommitted_selected_source_tamper(self.repo)

    def test_selected_source_symlink_rejected(self):
        checkout.selected_source_symlink_rejected(self.repo)

    def test_selected_directory_symlink_rejected(self):
        checkout.selected_directory_symlink_rejected(self.repo)

    def test_selected_checkout_symlink_rejected(self):
        checkout.selected_checkout_symlink_rejected(self.repo)

    def test_selected_admin_symlink_rejected(self):
        checkout.selected_admin_symlink_rejected(self.repo)

    def test_selected_origin_identity_mismatch(self):
        checkout.selected_origin_identity_mismatch(self.repo)

    def test_database_missing_selected_commit(self):
        checkout.database_missing_selected_commit(self.repo)

    def test_commit_object_hash_tamper(self):
        objects.commit_object_hash_tamper(self.repo)

    def test_tree_object_hash_tamper(self):
        objects.tree_object_hash_tamper(self.repo)

    def test_database_blob_object_tamper_rejected(self):
        objects.database_blob_object_tamper_rejected(self.repo)

    def test_real_git_output_cap_is_streamed(self):
        objects.real_git_output_cap_is_streamed(self, self.repo, G, S)

    def test_other_revision_in_same_group_symlink_tree_never_opened(self):
        objects.other_revision_in_same_group_symlink_tree_never_opened(self, self.repo)

    def test_file_tamper_between_observations_rejected(self):
        objects.file_tamper_between_observations_rejected(self, self.repo)

    def test_config_include_and_promisor_rejected(self):
        objects.config_include_and_promisor_rejected(self.repo)

    def test_shared_object_store_is_authenticated(self):
        objects.shared_object_store_is_authenticated(self, self.repo)

    def test_alternate_escape_rejected(self):
        objects.alternate_escape_rejected(self.repo)

    def test_alternate_cycle_rejected(self):
        objects.alternate_cycle_rejected(self.repo)

    def test_gitfile_and_common_admin_are_authenticated(self):
        objects.gitfile_and_common_admin_are_authenticated(self, self.repo)

    def test_committed_symlink_cannot_be_substituted_with_regular_file(self):
        objects.committed_symlink_cannot_be_substituted_with_regular_file(self.repo, G)

    def test_missing_pointer_rejected(self):
        objects.missing_pointer_rejected(self.repo)

    def test_missing_selected_group(self):
        objects.missing_selected_group(self.repo, G)

    def test_frozen_inventory_detects_admin_and_untracked_changes(self):
        objects.frozen_inventory_detects_admin_and_untracked_changes(self, self.repo)


class PureUnitDoubles(unittest.TestCase):
    """Pure AST/data/doubles only; not real cache/source/SDK acceptance."""

    def test_root_old724_exact_four_git_sources_and_registry_resvg(self):
        guard.root_old724_exact_four_git_sources_and_registry_resvg(self, G, S, BASE)

    def test_unsupported_or_mutable_revision_query_rejected(self):
        for source in ('git+https://example.invalid/a?branch=main#' + 'a' * 40,
                       'git+https://example.invalid/a?rev=bbbbbbb#' + 'a' * 40,
                       'git+https://example.invalid/a?rev=aaaaaaa&rev=aaaaaaa#' + 'a' * 40):
            with self.subTest(source=source), self.assertRaises(ValueError):
                S.locked_sources(lock([source]), G)

    def test_second_observation_change_is_fail_closed_unit_double(self):
        guard.second_observation_change_is_fail_closed_unit_double(self, G, S, BASE)

    def test_streamed_stdout_and_stderr_cap_before_allocation_unit_double(self):
        guard.streamed_stdout_and_stderr_cap_before_allocation_unit_double(self, G, S, BASE)

    def test_guard_rejects_nonold_lock_before_loading_helper(self):
        guard.guard_rejects_nonold_lock_before_loading_helper(self, G)

    def test_guard_loads_exact_pinned_library_raw_without_ambient_import(self):
        guard.guard_loads_exact_pinned_library_raw_without_ambient_import(self, G, BASE)

    def test_tampered_helper_rejected_before_compile_body_or_io_unit_double(self):
        guard.tampered_helper_rejected_before_compile_body_or_io_unit_double(self, G, BASE)

    def test_helper_load_budget_starts_before_retained_read_unit_double(self):
        guard.helper_load_budget_starts_before_retained_read_unit_double(self, G, BASE)

    def test_local_git_deadline_kills_and_reaps_only_owned_child_unit_double(self):
        guard.local_git_deadline_kills_and_reaps_only_owned_child_unit_double(self, G, S, BASE)

    def test_unchanged_guard_constants_functions_and_explicit_frozen_callers(self):
        guard.unchanged_guard_constants_functions_and_explicit_frozen_callers(self, G, BASE, DATA)

    def test_builder_postimage_all_signature_callers_and_no_other_edits(self):
        guard.builder_postimage_all_signature_callers_and_no_other_edits(self, DATA)

    def test_resource_limits_are_active(self):
        guard.resource_limits_are_active(self)


if __name__ == '__main__':
    unittest.main(verbosity=2)
