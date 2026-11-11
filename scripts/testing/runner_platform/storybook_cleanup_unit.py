"""Bounded POSIX-only Storybook artifact cleanup unit domain."""

from . import normal_unit as normal
from . import relevant_git_unit as relevant
from .common import InventoryError

FILE = 'scripts/testing/test_storybook_artifact_cleanup.py'
NAMES = {
    'test_change_inside_quarantine_is_kept_without_deletion',
    'test_dry_run_keeps_files_and_apply_removes_only_known_old_generated_directory',
    'test_exited_real_producer_legacy_and_timestamp_names_are_removed',
    'test_explicit_preservation_only_narrows_candidates',
    'test_failed_completion_journal_keeps_attempt_and_partial_evidence',
    'test_recent_nested_file_and_active_pid_are_kept',
    'test_replacement_at_original_name_after_quarantine_is_preserved',
    'test_replacement_before_rename_is_quarantined_and_never_deleted',
    'test_symlink_candidate_and_symlink_content_are_rejected_without_removal',
}
DOMAIN = {FILE + '::StorybookArtifactCleanupTests.' + name for name in NAMES}


def split(inventory, policy, suite, root, system):
    actual = {row['source_id'] for row in inventory['rows'] if row['source_id'].split('::')[0] == FILE}
    if actual != DOMAIN:
        raise InventoryError('storybook cleanup exact9 domain differs')
    for source in DOMAIN:
        entry = policy['sources'].get(source, {})
        if entry.get('classification') != 'X' or entry.get('required_os') != ['linux', 'macos']:
            raise InventoryError('storybook cleanup domain must remain X/LM')
    return relevant._partition(inventory, policy, suite, root, system, FILE,
                               {'StorybookArtifactCleanupTests': 9})


def run_domain(plan, output, system):
    if plan['host_os'] != system or (system == 'windows' and plan['selected']):
        raise InventoryError('storybook cleanup plan/host or Windows not-required differs')
    kind = 'storybook-cleanup-not-required' if system == 'windows' else 'storybook-cleanup-unit-only'
    record = normal.run_selected(plan, plan['new_suite'], output, kind=kind)
    relevant.verify_record(plan, record)
    return record
