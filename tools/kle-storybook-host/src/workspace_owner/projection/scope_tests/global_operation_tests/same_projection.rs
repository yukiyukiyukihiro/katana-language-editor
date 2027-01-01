use super::super::notice_fixture::{EDITED, INITIAL, NoticeCase, Snapshot};
use super::super::replacement::TestResult;
use crate::{
    WorkspaceEffectOutcome, WorkspaceGlobalOperation, WorkspaceLeaseProvider, WorkspaceRejection,
};
use std::rc::Rc;

pub(super) fn text_effect(
    case: &NoticeCase,
    provider: &WorkspaceLeaseProvider,
    text: &str,
) -> TestResult<katana_ui_core::egui::text_command_surface::KucOpaqueHostEffectBatch> {
    let owner = case.owner.try_borrow()?;
    let stamp = owner.binding_stamp()?;
    let scope = provider.effect_scope(&owner, &stamp, owner.projection.revision);
    let revision = case.host.state().revision;
    Ok(scope.effect(revision, super::super::notice_batches::edit(text)))
}

#[test]
fn failed_global_save_notice_survives_later_text_in_same_projection() -> TestResult {
    let case = NoticeCase::dirty()?;
    std::fs::write(case.directory.path().join("a.md"), "external writer")?;
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    let text = text_effect(&case, &provider, "same projection text")?;
    let save = provider
        .prepare_global_operation(WorkspaceGlobalOperation::Save)?
        .ok_or("Save effect missing")?;

    super::super::notice_batches::consume(save)?;
    let outcome = case.log.take();
    let Some(WorkspaceEffectOutcome::OperationRejected(error)) = outcome else {
        return Err("expected Save operation rejection".into());
    };
    let message = error.to_string();
    case.assert_notice(Some(&message));

    super::super::notice_batches::consume(text)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Applied)
    ));
    assert_eq!(case.host.state().text, "same projection text");
    case.assert_notice(Some(&message));
    assert_eq!(case.read()?, "external writer");
    Ok(())
}

#[test]
fn global_save_with_stale_edit_revision_does_not_write() -> TestResult {
    let case = NoticeCase::dirty()?;
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    let save = provider
        .prepare_global_operation(WorkspaceGlobalOperation::Save)?
        .ok_or("Save effect missing")?;
    let text = text_effect(&case, &provider, "same projection text")?;
    super::super::notice_batches::consume(text)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Applied)
    ));
    let before = Snapshot::capture(&case)?;

    super::super::notice_batches::consume(save)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::OldEditRevision
        ))
    ));
    before.unchanged(&case)?;
    assert_eq!(case.read()?, INITIAL);
    assert_eq!(case.host.state().text, "same projection text");
    assert!(case.host.state().dirty);
    assert_eq!(case.host.last_effect_error(), None);
    Ok(())
}

#[test]
fn committed_save_survives_later_rejected_text_effect() -> TestResult {
    let case = NoticeCase::dirty()?;
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    let text = stale_text_effect(&case, &provider)?;
    let save = provider
        .prepare_global_operation(WorkspaceGlobalOperation::Save)?
        .ok_or("Save effect missing")?;

    super::super::notice_batches::consume(save)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Applied)
    ));
    assert_eq!(case.read()?, EDITED);
    assert!(!case.host.state().dirty);
    let committed = Snapshot::capture(&case)?;

    text.consume_once().map_err(|error| format!("{error:?}"))?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::OldEditRevision
        ))
    ));
    committed.unchanged(&case)
}

fn stale_text_effect(
    case: &NoticeCase,
    provider: &WorkspaceLeaseProvider,
) -> TestResult<katana_ui_core::egui::text_command_surface::KucOpaqueHostEffectBatch> {
    let owner = case.owner.try_borrow()?;
    let stamp = owner.binding_stamp()?;
    let scope = provider.effect_scope(&owner, &stamp, owner.projection.revision);
    let revision = case.host.state().revision;
    Ok(scope.effect(
        revision
            .checked_sub(1)
            .ok_or("stale edit revision unavailable")?,
        super::super::notice_batches::edit("rejected text"),
    ))
}
