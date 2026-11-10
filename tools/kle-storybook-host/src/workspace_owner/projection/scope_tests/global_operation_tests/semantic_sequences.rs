use super::super::notice_fixture::{INITIAL, NoticeCase};
use super::super::replacement::TestResult;
use crate::{WorkspaceEffectOutcome, WorkspaceGlobalOperation, WorkspaceLeaseProvider};
use katana_ui_core::egui::text_command_surface::KucOpaqueHostEffectBatch;
use std::rc::Rc;

#[path = "semantic_sequences/search.rs"]
mod search;

#[test]
fn clean_global_save_then_same_projection_text_keeps_file_unchanged() -> TestResult {
    let case = NoticeCase::new(false)?;
    let before = case.host.state();
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    let text = super::same_projection::text_effect(&case, &provider, "new text")?;
    consume(&case, operation(&provider, WorkspaceGlobalOperation::Save)?)?;
    assert_eq!(case.host.state(), before);
    case.assert_notice(Some("existing notice"));
    consume(&case, text)?;
    let after = case.host.state();
    assert_eq!(after.text, "new text");
    assert_eq!(after.revision, before.revision + 1);
    assert_eq!(after.undo_len, before.undo_len + 1);
    assert!(after.dirty);
    assert_eq!(case.read()?, INITIAL);
    case.assert_notice(None);
    Ok(())
}

#[test]
fn global_find_roundtrip_preserves_query_options_session_and_document() -> TestResult {
    let case = NoticeCase::new(false)?;
    search::configure(&case)?;
    let before = case.host.state();
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    for visible in [true, false, true] {
        consume(
            &case,
            operation(&provider, WorkspaceGlobalOperation::ToggleDocSearch)?,
        )?;
        search::assert_current_and_session(&case, visible)?;
        assert_eq!(case.host.state(), before);
        assert_eq!(case.read()?, INITIAL);
    }
    Ok(())
}

fn operation(
    provider: &WorkspaceLeaseProvider,
    operation: WorkspaceGlobalOperation,
) -> TestResult<KucOpaqueHostEffectBatch> {
    provider
        .prepare_global_operation(operation)?
        .ok_or_else(|| "operation unavailable".into())
}

fn consume(case: &NoticeCase, effect: KucOpaqueHostEffectBatch) -> TestResult {
    super::super::notice_batches::consume(effect)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Applied)
    ));
    assert!(case.log.take().is_none());
    Ok(())
}
