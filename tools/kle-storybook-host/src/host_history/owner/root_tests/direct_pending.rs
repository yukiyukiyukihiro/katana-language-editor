use super::fixture::{Fixture, TestResult};
use crate::host::{HostError, State};
use katana_language_editor::editing::{ByteSelection, EditTransaction};
use katana_ui_core::text_surface::TextSurfaceClipboardOperation;

#[test]
fn pending_history_restore_guards_direct_transaction_clipboard_and_ingest() -> TestResult {
    let fixture = Fixture::observed_history()?;
    let mut candidate = fixture.pending_candidate()?;
    let before = candidate.clone();
    assert_transaction_rejected(&mut candidate)?;
    assert_clipboard_rejected(&mut candidate)?;
    assert!(matches!(
        candidate.ingest_clipboard_image(),
        Err(HostError::PendingHistoryRestore)
    ));
    assert_eq!(candidate.snapshot(), before.snapshot());
    assert_eq!(
        candidate.pending_history_restore,
        before.pending_history_restore
    );
    Ok(())
}

fn assert_transaction_rejected(candidate: &mut State) -> TestResult {
    let text = "later text";
    let replace = EditTransaction::new(
        candidate.snapshot(),
        text,
        ByteSelection::new(text.len(), text.len()),
    )?;
    assert!(matches!(
        candidate.apply_transaction(replace),
        Err(HostError::PendingHistoryRestore)
    ));
    Ok(())
}

fn assert_clipboard_rejected(candidate: &mut State) -> TestResult {
    assert!(matches!(
        candidate.apply_clipboard(
            TextSurfaceClipboardOperation::Paste,
            candidate.snapshot().selection(),
        ),
        Err(HostError::PendingHistoryRestore)
    ));
    Ok(())
}
