"""Actual tiny Git fixtures; no shared cache or mocked Git/filesystem results."""

from pathlib import Path
import unittest

from .prefixedsupport import tracked_link_targets as targets
from .prefixedsupport import tracked_link_parents as parents
from .prefixedsupport import tracked_link_observations as observations
from .prefixedsupport.relevant_git_scope_fixtures import open_modules
from .prefixedsupport.tracked_link_repository import LinkRepository


def setUpModule():
    global OWN, G, S
    OWN, G, S = open_modules(__file__)


def tearDownModule():
    OWN.cleanup()


def repository(case):
    return LinkRepository(case, Path(OWN.name), G, S)


class TrackedLinkFixtures(unittest.TestCase):

    def test_generic_file_tree_and_nested_alias_records(self):
        repo = repository(self)
        checkout, result = targets.prepare_aliases(repo)
        for name, target, mode in [('public-file', 'Cargo.toml', '100644'),
                                    ('public-tree', 'src', '040000'),
                                    ('nested/local-tree', 'nested/data', '040000'),
                                    ('executable', 'scripts/tool', '100755')]:
            with self.subTest(name=name):
                targets.generic_file_tree_and_nested_alias_records(repo, checkout, result, name, target, mode)
        self.assertFalse(any('/public-tree/' in p or '/local-tree/' in p for p in result['files']))

    def test_committed_target_bytes_not_waived_by_tree_alias(self):
        targets.committed_target_bytes_not_waived_by_tree_alias(repository(self))

    def test_committed_file_alias_target_bytes_not_waived(self):
        targets.committed_file_alias_target_bytes_not_waived(repository(self))

    def test_link_blob_must_match_raw_readlink(self):
        targets.link_blob_must_match_raw_readlink(repository(self))

    def test_absolute_parent_admin_dot_and_empty_components_rejected(self):
        for target in ('/etc/passwd', '../origin-floem/Cargo.toml',
                       '.git/config', 'src/.git/config', './Cargo.toml', 'src//lib.rs'):
            with self.subTest(target=target):
                targets.absolute_parent_admin_dot_and_empty_components_rejected(repository(self), target)

    def test_authorized_src_parent_target_has_full_proof(self):
        targets.authorized_src_parent_target_has_full_proof(repository(self))

    def test_missing_and_untracked_targets_rejected(self):
        for present in (False, True):
            with self.subTest(untracked_present=present):
                targets.missing_and_untracked_targets_rejected(repository(self), present)

    def test_untracked_tree_target_rejected(self):
        targets.untracked_tree_target_rejected(repository(self))

    def test_direct_chain_and_cycle_rejected(self):
        for links in ({'alias': 'other', 'other': 'Cargo.toml'}, {'alias': 'other', 'other': 'alias'}):
            with self.subTest(links=links):
                targets.direct_chain_and_cycle_rejected(repository(self), links)

    def test_intermediate_alias_chain_rejected(self):
        targets.intermediate_alias_chain_rejected(repository(self))

    def test_target_substituted_with_symlink_rejected(self):
        targets.target_substituted_with_symlink_rejected(repository(self))

    def test_target_tree_substituted_with_outside_link_rejected(self):
        targets.target_tree_substituted_with_outside_link_rejected(repository(self))

    def test_missing_link_rejected(self):
        targets.missing_link_rejected(repository(self))

    def test_missing_actual_tracked_targets_rejected(self):
        for target in ('Cargo.toml', 'src'):
            with self.subTest(target=target):
                targets.missing_actual_tracked_targets_rejected(repository(self), target)

    def test_tracked_tree_alias_cannot_be_substituted_with_directory(self):
        targets.tracked_tree_alias_cannot_be_substituted_with_directory(repository(self))

    def test_executable_target_mode_still_authenticated(self):
        targets.executable_target_mode_still_authenticated(repository(self))

    def test_alias_does_not_allow_untracked_link(self):
        targets.alias_does_not_allow_untracked_link(repository(self))

    def test_admin_and_store_still_strict_before_alias(self):
        for location in ('admin', 'database'):
            with self.subTest(location=location):
                targets.admin_and_store_still_strict_before_alias(repository(self), location)

    def test_link_blob_objects_authenticated_in_both_stores(self):
        for location in ('admin', 'database'):
            with self.subTest(location=location):
                targets.link_blob_objects_authenticated_in_both_stores(repository(self), location)

    def test_link_identity_only_replacement_between_observations(self):
        observations.link_identity_only_replacement_between_observations(repository(self))

    def test_target_file_identity_only_replacement_between_observations(self):
        observations.target_file_identity_only_replacement_between_observations(repository(self))

    def test_target_tree_identity_only_replacement_between_observations(self):
        observations.target_tree_identity_only_replacement_between_observations(repository(self))

    def test_target_bytes_changed_between_observations(self):
        observations.target_bytes_changed_between_observations(repository(self))

    def test_link_bytes_changed_between_observations(self):
        observations.link_bytes_changed_between_observations(repository(self))


class ParentLinkFixtures(unittest.TestCase):

    def test_parent_files_license_and_readme(self):
        parents.parent_files_license_and_readme(repository(self))

    def test_parent_directory_target(self):
        parents.parent_directory_target(repository(self))

    def test_sibling_code_two_parent_components(self):
        parents.sibling_code_two_parent_components(repository(self))

    def test_exact_root_boundary_directory_target(self):
        parents.exact_root_boundary_directory_target(repository(self))

    def test_exact_root_boundary_then_forward(self):
        parents.exact_root_boundary_then_forward(repository(self))

    def test_repeated_authenticated_push_pop(self):
        parents.repeated_authenticated_push_pop(repository(self))

    def test_missing_prefix_cannot_be_lexically_eliminated(self):
        for raw in ('missing/../Cargo.toml', '../missing/../Cargo.toml'):
            with self.subTest(raw=raw):
                parents.missing_prefix_cannot_be_lexically_eliminated(repository(self), raw)

    def test_actual_untracked_directory_prefix_cannot_be_eliminated(self):
        parents.actual_untracked_directory_prefix_cannot_be_eliminated(repository(self))

    def test_tracked_alias_prefix_cannot_be_eliminated(self):
        parents.tracked_alias_prefix_cannot_be_eliminated(repository(self))

    def test_untracked_alias_prefix_cannot_be_eliminated(self):
        parents.untracked_alias_prefix_cannot_be_eliminated(repository(self))

    def test_regular_file_prefix_cannot_be_eliminated(self):
        parents.regular_file_prefix_cannot_be_eliminated(repository(self))

    def test_escape_then_reentry_still_rejected(self):
        checkout = repository(self).row['checkout']
        for name, raw in (('alias', '../' + checkout.name + '/Cargo.toml'),
                          ('nested/alias', '../../' + checkout.name + '/Cargo.toml')):
            with self.subTest(raw=raw):
                parents.escape_then_reentry_still_rejected(repository(self), name, raw)

    def test_one_above_root_rejected_at_each_depth(self):
        for name, raw in (('alias', '../Cargo.toml'), ('a/alias', '../../Cargo.toml'),
                          ('a/b/alias', '../../../Cargo.toml')):
            with self.subTest(name=name):
                parents.one_above_root_rejected_at_each_depth(repository(self), name, raw)

    def test_popped_tracked_tree_missing_after_source_checks(self):
        observations.popped_tracked_tree_missing_after_source_checks(repository(self))

    def test_popped_tracked_tree_alias_after_source_checks(self):
        observations.popped_tracked_tree_alias_after_source_checks(repository(self))

    def test_parent_target_bytes_tamper_rejected(self):
        parents.parent_target_bytes_tamper_rejected(repository(self))

    def test_parent_tree_descendant_tamper_rejected(self):
        parents.parent_tree_descendant_tamper_rejected(repository(self))

    def test_parent_executable_mode_tamper_rejected(self):
        parents.parent_executable_mode_tamper_rejected(repository(self))

    def test_parent_target_and_link_second_observation_identity(self):
        for which in ('target', 'link', 'popped-tree'):
            with self.subTest(which=which):
                observations.parent_target_and_link_second_observation_identity(repository(self), which)

    def test_parent_target_objects_authenticated_in_both_stores(self):
        for location in ('admin', 'database'):
            with self.subTest(location=location):
                parents.parent_target_objects_authenticated_in_both_stores(repository(self), location)
