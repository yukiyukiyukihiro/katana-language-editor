use super::notice_batches::{command, consume, selection};
use super::notice_fixture::{NoticeCase, Snapshot};
use super::replacement::{TestResult, disk};
use crate::{WorkspaceEffectOutcome, WorkspaceProjectionError, WorkspaceRejection};

#[test]
fn scope_notice_readonly_save_preserves_notice_document_and_disk() -> TestResult {
    let case = NoticeCase::new(true)?;
    let effect = case.effect(command("save"))?;
    let before = Snapshot::capture(&case)?;
    consume(effect)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Applied)
    ));
    before.unchanged(&case)
}

#[test]
fn scope_notice_old_edit_save_preserves_notice_document_and_disk() -> TestResult {
    let case = NoticeCase::dirty()?;
    *case.host.effect_error_slot().borrow_mut() = Some("existing notice".into());
    let effect = case.effect_at(command("save"), 1)?;
    let before = Snapshot::capture(&case)?;
    consume(effect)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::OldEditRevision
        ))
    ));
    before.unchanged(&case)
}

#[test]
fn scope_notice_old_projection_save_preserves_notice_document_and_disk() -> TestResult {
    let case = NoticeCase::dirty()?;
    *case.host.effect_error_slot().borrow_mut() = Some("existing notice".into());
    let effect = case.effect(command("save"))?;
    let _current = case.effect(selection())?;
    let before = Snapshot::capture(&case)?;
    consume(effect)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::OldProjection
        ))
    ));
    before.unchanged(&case)
}

#[test]
fn scope_notice_borrow_conflict_is_fault_before_save_io() -> TestResult {
    let case = NoticeCase::dirty()?;
    *case.host.effect_error_slot().borrow_mut() = Some("existing notice".into());
    let effect = case.effect(command("save"))?;
    let before = Snapshot::capture(&case)?;
    let errors = case.host.effect_error_slot();
    let held = errors.borrow();
    assert!(effect.consume_once().is_err());
    assert_eq!(held.as_deref(), Some("existing notice"));
    drop(held);
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Fault(
            WorkspaceProjectionError::HostBorrow
        ))
    ));
    before.unchanged(&case)
}

#[test]
fn scope_notice_host_borrow_fault_preserves_notice_and_disk() -> TestResult {
    let case = NoticeCase::dirty()?;
    *case.host.effect_error_slot().borrow_mut() = Some("existing notice".into());
    let effect = case.effect(command("save"))?;
    let before = Snapshot::capture(&case)?;
    let shared = case.host.shared();
    let held = shared.borrow();
    assert!(effect.consume_once().is_err());
    drop(held);
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Fault(
            WorkspaceProjectionError::HostBorrow
        ))
    ));
    before.unchanged(&case)
}

#[test]
fn scope_notice_stale_save_checks_guard_before_current_notice_borrow() -> TestResult {
    let case = NoticeCase::dirty()?;
    *case.host.effect_error_slot().borrow_mut() = Some("old-notice".into());
    let stale_save = case.effect(command("save"))?;
    let current = case.replace()?;
    let before = Snapshot::capture(&case)?;
    let new_state = current.state();
    let files = disk(case.directory.path())?;
    let errors = current.effect_error_slot();
    let held = errors.borrow_mut();
    consume(stale_save)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::BindingChanged
        ))
    ));
    assert_eq!(held.as_deref(), Some("new-notice"));
    drop(held);
    assert_eq!(current.state(), new_state);
    assert_eq!(current.last_effect_error().as_deref(), Some("new-notice"));
    assert_eq!(disk(case.directory.path())?, files);
    before.unchanged(&case)
}

#[test]
fn scope_notice_owner_borrow_fault_preserves_notice_and_disk() -> TestResult {
    let case = NoticeCase::dirty()?;
    *case.host.effect_error_slot().borrow_mut() = Some("existing notice".into());
    let effect = case.effect(command("save"))?;
    let before = Snapshot::capture(&case)?;
    let held = case.owner.borrow_mut();
    assert!(effect.consume_once().is_err());
    drop(held);
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Fault(
            WorkspaceProjectionError::OwnerBorrow
        ))
    ));
    before.unchanged(&case)
}
