use super::notice_batches::{command, consume, selection};
use super::notice_fixture::{EDITED, FOREIGN, INITIAL, NoticeCase, Snapshot};
use super::replacement::TestResult;
use crate::{HostError, StorageError, WorkspaceEffectOutcome, WorkspaceProjectionError};
use katana_ui_core::{
    atom::TextAreaEvent,
    molecule::command_chrome::{CommandChromeDropdownCloseReason, CommandChromeToolbarEvent},
    text_surface::TextSurfaceEvent,
};

fn reject_conflict(case: &NoticeCase) -> TestResult<String> {
    case.write(FOREIGN)?;
    let before = case.host.state();
    consume(case.effect(command("save"))?)?;
    let expected = HostError::Storage(StorageError::ExternalChange {
        path: std::fs::canonicalize(case.directory.path().join("a.md"))?,
    })
    .to_string();
    match case.log.take() {
        Some(WorkspaceEffectOutcome::OperationRejected(
            error @ HostError::Storage(StorageError::ExternalChange { .. }),
        )) => assert_eq!(error.to_string(), expected),
        other => return Err(format!("expected real storage conflict, got {other:?}").into()),
    }
    assert!(case.log.take().is_none());
    assert_eq!(case.host.state(), before);
    assert_eq!(case.read()?, FOREIGN);
    let shared = case.host.shared();
    let state = shared.borrow();
    assert_eq!(state.pending_save_revision, None);
    assert!(!state.storage.has_pending_save());
    case.assert_notice(Some(&expected));
    Ok(expected)
}

#[test]
fn scope_notice_real_conflict_is_displayed_and_fifo_keeps_rejection() -> TestResult {
    let case = NoticeCase::dirty()?;
    let message = reject_conflict(&case)?;
    case.dispatch(selection())?;
    case.assert_notice(Some(&message));
    let before = Snapshot::capture(&case)?;
    let rejected = case.effect(command("save"))?;
    consume(rejected)?;
    let applied = case.effect(selection())?;
    consume(applied)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::OperationRejected(
            HostError::Storage(_)
        ))
    ));
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Applied)
    ));
    before.unchanged(&case)
}

#[test]
fn scope_notice_successful_explicit_save_clears_after_real_conflict() -> TestResult {
    let case = NoticeCase::dirty()?;
    reject_conflict(&case)?;
    case.write(INITIAL)?;
    case.dispatch(command("save"))?;
    assert_eq!(case.read()?, EDITED);
    assert!(!case.host.state().dirty);
    case.assert_notice(None);
    Ok(())
}

#[test]
fn scope_notice_clean_save_with_notification_event_preserves_notice() -> TestResult {
    let case = NoticeCase::new(true)?;
    let mut batch = command("save");
    batch
        .toolbar
        .push(CommandChromeToolbarEvent::DropdownClosed {
            action_id: "code_block".into(),
            reason: CommandChromeDropdownCloseReason::Escape,
        });
    consume(case.effect(batch)?)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Applied)
    ));
    case.assert_notice(Some("existing notice"));
    assert_eq!(case.read()?, INITIAL);
    Ok(())
}

#[test]
fn scope_notice_clean_save_with_text_selection_notification_preserves_notice() -> TestResult {
    let case = NoticeCase::new(true)?;
    let mut batch = command("save");
    batch.text.push(TextSurfaceEvent::SelectionChanged {
        selection_start: 0,
        selection_end: 1,
    });
    consume(case.effect(batch)?)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Applied)
    ));
    assert_eq!(case.host.state().selection.anchor(), 0);
    assert_eq!(case.host.state().selection.focus(), 1);
    case.assert_notice(Some("existing notice"));
    assert_eq!(case.read()?, INITIAL);
    Ok(())
}

#[test]
fn scope_notice_clean_save_mixed_with_text_edit_keeps_existing_clear_behavior() -> TestResult {
    let case = NoticeCase::new(false)?;
    let text = "edited text";
    let mut batch = command("save");
    batch.text = vec![
        TextSurfaceEvent::TextArea(TextAreaEvent::Change(text.into())),
        TextSurfaceEvent::SelectionChanged {
            selection_start: text.len(),
            selection_end: text.len(),
        },
    ];
    consume(case.effect(batch)?)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Applied)
    ));
    case.assert_notice(None);
    assert_eq!(case.read()?, text);
    Ok(())
}

#[test]
fn scope_notice_clean_save_mixed_with_another_command_keeps_existing_clear_behavior() -> TestResult
{
    let case = NoticeCase::new(false)?;
    let mut batch = command("save");
    batch
        .toolbar
        .push(CommandChromeToolbarEvent::CommandActivated {
            action_id: "search".into(),
        });
    consume(case.effect(batch)?)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Applied)
    ));
    case.assert_notice(None);
    assert_eq!(case.read()?, INITIAL);
    Ok(())
}

#[test]
fn scope_notice_nonempty_selection_preserves_notice_and_applies_selection() -> TestResult {
    let case = NoticeCase::new(false)?;
    let before = case.host.state();
    case.dispatch(selection())?;
    let mut expected = before;
    expected.selection = katana_language_editor::editing::ByteSelection::new(1, 2);
    assert_eq!(case.host.state(), expected);
    assert_eq!(case.read()?, INITIAL);
    case.assert_notice(Some("existing notice"));
    Ok(())
}

#[test]
fn scope_notice_unknown_failure_keeps_fault_and_previous_notice() -> TestResult {
    let case = NoticeCase::dirty()?;
    *case.host.effect_error_slot().borrow_mut() = Some("existing notice".into());
    let effect = case.effect(command("unknown_command"))?;
    let before = Snapshot::capture(&case)?;
    assert!(effect.consume_once().is_err());
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Fault(
            WorkspaceProjectionError::Host(HostError::UnsupportedEvent)
        ))
    ));
    before.unchanged(&case)
}
