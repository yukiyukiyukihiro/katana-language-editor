use super::expected::ExpectedRegistry;
use super::save_expectations;
use super::{TestResult, fixture::Fixture};
use crate::{
    ActiveDocumentView, FunctionalEditorHost, WorkspaceBindingStamp, WorkspaceBulkClose,
    WorkspaceCloseOutcome, WorkspaceOwnerUnavailable,
};
use std::{fs, rc::Rc};

const AFTER_FORCE: ExpectedRegistry = ExpectedRegistry {
    slots: &[(1, false, false), (2, false, true)],
    raw: Some(0),
    recent: &[(0, false)],
    pending: &[],
    deleted: &[0],
};
const AFTER_RESTORE: ExpectedRegistry = ExpectedRegistry {
    slots: &[(1, false, false), (2, false, true), (0, false, true)],
    raw: Some(2),
    recent: &[],
    pending: &[],
    deleted: &[],
};

#[test]
fn normal_dirty_close_is_pending_without_document_or_disk_mutation() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    let stamp = f.owner.binding_stamp()?;
    let disk = f.disk()?;
    let settings = f.owner.view().settings.settings();
    let result = f.owner.request_close_document(0)?;
    assert_eq!(
        result.outcome.outcome,
        WorkspaceCloseOutcome::PendingConfirmation { index: 0 }
    );
    assert!(result.outcome.persistence.is_none());
    assert_eq!(
        result.outcome.unavailable,
        vec![WorkspaceOwnerUnavailable::DirtyConfirmationUi]
    );
    assert_eq!(result.binding_epoch?, 0);
    assert_eq!(f.owner.view().pending_close_confirm, Some(0));
    assert_eq!(f.owner.view().settings.settings(), settings);
    assert!(f.owner.accepts_binding(&stamp)?);
    assert_eq!(f.disk()?, disk);
    f.unchanged_hosts()
}

#[test]
fn explicit_force_clears_pending_and_restore_same_path_has_new_rcs() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    let old = f.owner.coordinator.active_host().ok_or("old host")?.clone();
    let stamp = f.owner.binding_stamp()?;
    f.owner.request_close_document(0)?;
    f.expected = AFTER_FORCE;
    let forced = f.owner.force_close_document(0)?;
    f.unchanged_hosts()?;
    save_expectations::unregistered_close(&forced.outcome.persistence)?;
    forced.outcome.persistence.ok_or("missing force save")??;
    assert_eq!(forced.binding_epoch?, 1);
    assert_eq!(f.owner.view().pending_close_confirm, None);
    assert!(f.owner.view().groups.groups().is_empty());
    let restored = f.owner.restore_closed_document()?;
    AFTER_RESTORE.check(&f)?;
    f.retained_original(1, 2)?;
    save_expectations::unregistered(&restored.outcome.as_ref().ok_or("restore")?.final_save)?;
    restored.outcome.ok_or("missing restore")?.final_save?;
    assert_eq!(restored.binding_epoch?, 2);
    verify_restored(&f, old, stamp)
}

fn verify_restored(
    f: &Fixture,
    old: FunctionalEditorHost,
    stamp: WorkspaceBindingStamp,
) -> TestResult {
    let actual = f.owner.coordinator.active_host().ok_or("restored host")?;
    assert!(!Rc::ptr_eq(&old.shared(), &actual.shared()));
    assert!(!Rc::ptr_eq(
        &old.effect_error_slot(),
        &actual.effect_error_slot()
    ));
    assert_eq!(actual.state().text, fs::read_to_string(&f.paths[0])?);
    assert!(!f.owner.accepts_binding(&stamp)?);
    for original in &f.originals {
        original.unchanged()?;
    }
    Ok(())
}

#[test]
fn pin_removes_member_without_empty_cleanup_and_pinned_normal_close_does_not_save() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    f.expected.slots = &[(0, true, true), (1, false, false), (2, false, true)];
    let pin = f.owner.toggle_pin(0)?;
    assert_eq!(pin.outcome.pinned, Some(true));
    save_expectations::unregistered(&pin.outcome.persistence)?;
    pin.outcome.persistence?;
    assert_eq!(pin.binding_epoch?, 0);
    assert_eq!(f.owner.view().groups.groups().len(), 1);
    assert!(f.owner.view().groups.groups()[0].members.is_empty());
    assert_empty_pin_files(&f)?;
    let disk = f.disk()?;
    let normal = f.owner.request_close_document(0)?;
    assert_eq!(normal.outcome.outcome, WorkspaceCloseOutcome::Pinned);
    assert!(normal.outcome.persistence.is_none());
    assert_eq!(f.disk()?, disk);
    let invalid_pin = f.owner.toggle_pin(91)?;
    assert_eq!(invalid_pin.outcome.pinned, None);
    save_expectations::unregistered(&invalid_pin.outcome.persistence)?;
    invalid_pin.outcome.persistence?;
    assert_empty_pin_files(&f)?;
    f.unchanged_hosts()
}

fn assert_empty_pin_files(f: &Fixture) -> TestResult {
    let settings = save_expectations::settings(
        f,
        &[0, 1, 2],
        Some(0),
        serde_json::json!({"confirm_close_dirty_tab":true}),
    );
    let global = serde_json::json!({"persisted":[],"histories":[],
        "open_workspace_tabs":[],"active_workspace":null});
    let session = save_expectations::session(
        f,
        &[(0, true), (1, false), (2, false)],
        Some(0),
        save_expectations::group(f, &[]),
    );
    save_expectations::files(f, &settings, &global, &session)
}

#[test]
fn invalid_force_saves_but_invalid_others_does_not() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    let disk = f.disk()?;
    let others = f
        .owner
        .close_documents_bulk(WorkspaceBulkClose::Others(91))?;
    assert_eq!(
        others.outcome.outcome,
        WorkspaceCloseOutcome::InvalidOthersIndex
    );
    assert!(others.outcome.persistence.is_none());
    assert_eq!(f.disk()?, disk);
    let forced = f.owner.force_close_document(91)?;
    assert_eq!(
        forced.outcome.outcome,
        WorkspaceCloseOutcome::Closed { path: None }
    );
    save_expectations::unregistered_close(&forced.outcome.persistence)?;
    forced
        .outcome
        .persistence
        .ok_or("missing invalid force save")??;
    assert_eq!(
        forced.outcome.unavailable,
        vec![WorkspaceOwnerUnavailable::ClosedTabPreviews]
    );
    assert_eq!(forced.binding_epoch?, 0);
    f.unchanged_hosts()
}

#[test]
fn bulk_all_keeps_original_dirty_bypass_without_prompting() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    f.expected = ExpectedRegistry {
        slots: &[],
        raw: None,
        recent: &[(0, false), (1, false), (2, false)],
        pending: &[],
        deleted: &[0, 1, 2],
    };
    let all = f.owner.close_documents_bulk(WorkspaceBulkClose::All)?;
    save_expectations::unregistered_close(&all.outcome.persistence)?;
    all.outcome.persistence.ok_or("missing bulk save")??;
    assert_eq!(all.binding_epoch?, 1);
    assert_eq!(f.owner.view().active, ActiveDocumentView::None);
    assert_eq!(f.owner.view().pending_close_confirm, None);
    f.unchanged_hosts()
}
