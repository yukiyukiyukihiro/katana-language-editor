use super::{Case, Snapshot, TestResult, fixture};
use std::path::Path;

pub(super) fn snapshot(case: &Case) -> TestResult<Snapshot> {
    let owner = case.owner.borrow();
    let view = owner.view();
    Ok(Snapshot {
        active: view.active.clone(),
        raw_active: view.raw_active_index,
        documents: view.documents.clone(),
        projection_revision: owner.projection.revision,
        groups: view.groups.groups().to_vec(),
        pending_close_confirm: view.pending_close_confirm,
        pending_close_raw_index: view.pending_close_raw_index,
        pending_close_request: owner.pending_close_request(),
        pending_inline_rename_group: owner.pending_inline_rename_group().map(str::to_owned),
        pending_popup_action: owner.pending_group_popup_action().cloned(),
        pending_tab_pin: owner.pending_tab_pin(),
        pending_tab_pin_identity: owner.pending_tab_pin_identity(),
        pending_tab_close_identity: owner.pending_tab_close_identity(),
        pending_tab_bulk_close: owner.pending_tab_bulk_close(),
        pending_tab_restore: owner.pending_tab_restore(),
        pending_tab_group_creation: owner.pending_tab_group_creation().map(Path::to_path_buf),
        pending_tab_group_add: pending_group_add(&owner),
        pending_tab_group_removal: owner.pending_tab_group_removal().map(Path::to_path_buf),
        recently_closed: recent_history(&owner),
        pending_tab_selection: owner.pending_tab_selection().map(Path::to_path_buf),
        search_modal_open: view.search_modal_open,
        binding_epoch: view.binding_epoch,
        settings_save_error: view.settings_save_error.map(str::to_owned),
        files: fixture::persisted_files(case)?,
    })
}

pub(super) fn assert_unchanged(case: &Case, before: &Snapshot) -> TestResult {
    let after = snapshot(case)?;
    assert_eq!(after.active, before.active);
    assert_eq!(after.raw_active, before.raw_active);
    assert_eq!(after.documents, before.documents);
    assert_eq!(after.projection_revision, before.projection_revision);
    assert_eq!(after.groups, before.groups);
    assert_eq!(after.recently_closed, before.recently_closed);
    assert_pending(&after, before);
    assert_eq!(after.search_modal_open, before.search_modal_open);
    assert_eq!(after.binding_epoch, before.binding_epoch);
    assert_eq!(after.settings_save_error, before.settings_save_error);
    assert_eq!(after.files, before.files);
    Ok(())
}

fn assert_pending(after: &Snapshot, before: &Snapshot) {
    assert_pending_groups(after, before);
    assert_eq!(after.pending_close_confirm, before.pending_close_confirm);
    assert_eq!(
        after.pending_close_raw_index,
        before.pending_close_raw_index
    );
    assert_eq!(after.pending_close_request, before.pending_close_request);
    assert_eq!(after.pending_tab_selection, before.pending_tab_selection);
    assert_eq!(after.pending_tab_pin, before.pending_tab_pin);
    assert_eq!(
        after.pending_tab_pin_identity,
        before.pending_tab_pin_identity
    );
    assert_eq!(after.pending_tab_restore, before.pending_tab_restore);
    assert_eq!(after.pending_tab_bulk_close, before.pending_tab_bulk_close);
    assert_eq!(
        after.pending_tab_close_identity,
        before.pending_tab_close_identity
    );
}

fn assert_pending_groups(after: &Snapshot, before: &Snapshot) {
    assert_eq!(
        after.pending_inline_rename_group,
        before.pending_inline_rename_group
    );
    assert_eq!(after.pending_popup_action, before.pending_popup_action);
    assert_eq!(
        after.pending_tab_group_creation,
        before.pending_tab_group_creation
    );
    assert_eq!(after.pending_tab_group_add, before.pending_tab_group_add);
    assert_eq!(
        after.pending_tab_group_removal,
        before.pending_tab_group_removal
    );
}

fn pending_group_add(owner: &crate::WorkspaceAppOwner) -> Option<(String, std::path::PathBuf)> {
    owner
        .pending_tab_group_add()
        .map(|(group, path)| (group.to_owned(), path.to_owned()))
}

fn recent_history(owner: &crate::WorkspaceAppOwner) -> Vec<(std::path::PathBuf, bool)> {
    owner
        .coordinator
        .registry_for_owner()
        .recently_closed()
        .map(|(path, pinned)| (path.to_owned(), pinned))
        .collect()
}

pub(super) fn assert_rejection(case: &Case, expected: crate::WorkspaceTabRejection) {
    let mut records = case.log.drain();
    assert!(
        matches!(records.pop(), Some(crate::WorkspaceTabOutcome::Rejected(actual)) if actual == expected)
    );
    assert!(records.is_empty());
}
