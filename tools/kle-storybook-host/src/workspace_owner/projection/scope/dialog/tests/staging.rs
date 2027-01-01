use super::{
    WorkspaceEffectOutcome, WorkspaceRejection,
    support::{Case, TestResult, empty, event},
};
use katana_language_editor::editing::ByteSelection;
use katana_ui_core::{
    egui::text_command_surface::{KucOpaqueHostEffectBatch, SelectionDialogOperation},
    text_surface::TextSurfaceEvent,
};

fn mixed_effect(case: &Case) -> TestResult<KucOpaqueHostEffectBatch> {
    let mut batch = empty();
    batch.text.push(TextSurfaceEvent::SelectionChanged {
        selection_start: 1,
        selection_end: 2,
    });
    let scope = case.scope()?.with_staging(case.provider.staging.capture()?);
    Ok(scope.effect_with_dialog(
        case.host()?.state().revision,
        batch,
        vec![event(SelectionDialogOperation::Closed)],
        None,
    ))
}

fn consume(effect: KucOpaqueHostEffectBatch) -> TestResult {
    effect
        .consume_once()
        .map_err(|error| format!("{error:?}").into())
}

fn assert_unchanged(case: &Case, before: &crate::DocumentState) -> TestResult {
    assert_eq!(case.host()?.state(), *before);
    assert!(case.owner.borrow().view().search_modal_open);
    case.assert_no_dialog_outcomes()
}

#[test]
fn mixed_document_and_dialog_wait_for_explicit_consumption() -> TestResult {
    let case = Case::new(Some(0))?;
    let before = case.host()?.state();
    let log = case.provider.effect_log()?;
    let staged = case.provider.begin_staged_document_frame()?;
    consume(mixed_effect(&case)?)?;
    assert_unchanged(&case, &before)?;
    assert!(log.take().is_none());
    let mut pending = staged.take()?;
    assert_eq!(pending.len(), 1);
    pending
        .pop()
        .ok_or("mixed effect missing")?
        .consume()
        .map_err(|error| format!("{error:?}"))?;
    let mut expected = before;
    expected.selection = ByteSelection::new(1, 2);
    assert_eq!(case.host()?.state(), expected);
    assert!(!case.owner.borrow().view().search_modal_open);
    assert!(matches!(
        log.drain().as_slice(),
        [
            WorkspaceEffectOutcome::Applied,
            WorkspaceEffectOutcome::Applied
        ]
    ));
    Ok(())
}

#[test]
fn discarded_mixed_batch_has_no_document_or_dialog_effect() -> TestResult {
    let case = Case::new(Some(0))?;
    let before = case.host()?.state();
    let staged = case.provider.begin_staged_document_frame()?;
    consume(mixed_effect(&case)?)?;
    staged.discard();
    assert_unchanged(&case, &before)?;
    assert_rejected(&case)
}

#[test]
fn mixed_batch_arriving_after_discard_cannot_apply_immediately() -> TestResult {
    let case = Case::new(Some(0))?;
    let before = case.host()?.state();
    let staged = case.provider.begin_staged_document_frame()?;
    let late = mixed_effect(&case)?;
    staged.discard();
    consume(late)?;
    assert_unchanged(&case, &before)?;
    assert_rejected(&case)
}

fn assert_rejected(case: &Case) -> TestResult {
    assert!(matches!(
        case.provider.effect_log()?.drain().as_slice(),
        [WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::StagedFrameClosed
        )]
    ));
    Ok(())
}
