use super::fixture::{Fixture, TestResult};
use crate::{
    effects::HostEffectApplier,
    event_batch::EventBatch,
    host::{HostError, State},
};
use katana_ui_core::{
    atom::TextAreaEvent,
    molecule::command_chrome::CommandChromeToolbarEvent,
    text_surface::{TextSurfaceEvent, TextSurfaceHistoryOperation},
};
use std::fs;

#[test]
fn actual_root_observations_make_pending_undo_block_later_events_atomically() -> TestResult {
    let fixture = Fixture::observed_history()?;
    let candidate = fixture.pending_candidate()?;
    let expected = fixture.host.shared().borrow().clone();
    assert_eq!(candidate.snapshot().text(), "seed body");
    assert_eq!(fixture.host.state().text, "changed body");
    assert!(expected.pending_history_restore.is_none());
    let disk = fs::read(&fixture.path)?;
    let selection = candidate.snapshot().selection().range();
    assert_paste_is_rejected(&fixture, &expected, &disk, selection)?;
    assert_toolbar_ingest_is_rejected(&fixture, &expected, &disk)?;
    assert_save_is_rejected(&fixture, &expected, &disk)?;
    assert_duplicate_undo_is_rejected(&fixture, &expected, &disk)?;
    assert_later_text_is_rejected(&fixture, &expected, &disk)?;
    Ok(())
}

fn assert_paste_is_rejected(
    fixture: &Fixture,
    expected: &State,
    disk: &[u8],
    selection: std::ops::Range<usize>,
) -> TestResult {
    let paste = TextSurfaceEvent::ClipboardRequested {
        operation: katana_ui_core::text_surface::TextSurfaceClipboardOperation::Paste,
        selection_start: selection.start,
        selection_end: selection.end,
    };
    assert_rejected(
        fixture,
        vec![undo(), paste],
        Vec::new(),
        expected,
        disk,
        ExpectedBatchError::MixedEditAndHistory,
    )
}

fn assert_toolbar_ingest_is_rejected(
    fixture: &Fixture,
    expected: &State,
    disk: &[u8],
) -> TestResult {
    assert_rejected(
        fixture,
        vec![undo()],
        vec![command("ingest_clipboard")],
        expected,
        disk,
        ExpectedBatchError::PendingHistoryRestore,
    )
}

fn assert_save_is_rejected(fixture: &Fixture, expected: &State, disk: &[u8]) -> TestResult {
    assert_rejected(
        fixture,
        vec![undo()],
        vec![command("save")],
        expected,
        disk,
        ExpectedBatchError::PendingHistoryRestore,
    )
}

fn assert_duplicate_undo_is_rejected(
    fixture: &Fixture,
    expected: &State,
    disk: &[u8],
) -> TestResult {
    assert_rejected(
        fixture,
        vec![undo(), undo()],
        Vec::new(),
        expected,
        disk,
        ExpectedBatchError::PendingHistoryRestore,
    )
}

fn assert_later_text_is_rejected(fixture: &Fixture, expected: &State, disk: &[u8]) -> TestResult {
    let later = TextSurfaceEvent::TextArea(TextAreaEvent::Change("later".into()));
    assert_rejected(
        fixture,
        vec![undo(), later],
        Vec::new(),
        expected,
        disk,
        ExpectedBatchError::MixedEditAndHistory,
    )
}

fn assert_rejected(
    fixture: &Fixture,
    text: Vec<TextSurfaceEvent>,
    toolbar: Vec<CommandChromeToolbarEvent>,
    expected: &State,
    disk: &[u8],
    expected_error: ExpectedBatchError,
) -> TestResult {
    let batch = EventBatch {
        text,
        toolbar,
        search: Vec::new(),
    };
    assert_rejected_without_commit(fixture, batch, expected, disk, expected_error)
}

fn assert_rejected_without_commit(
    fixture: &Fixture,
    batch: EventBatch,
    expected: &State,
    disk: &[u8],
    expected_error: ExpectedBatchError,
) -> TestResult {
    let shared = fixture.host.shared();
    let projection = shared.borrow().latest_projection_revision;
    let revision = shared.borrow().snapshot().revision();
    let result = HostEffectApplier::apply_bound_batch(&shared, revision, projection, batch, None);
    match (result, expected_error) {
        (Err(HostError::PendingHistoryRestore), ExpectedBatchError::PendingHistoryRestore)
        | (Err(HostError::MixedEditAndHistory), ExpectedBatchError::MixedEditAndHistory) => {}
        (result, _) => return Err(format!("unexpected batch result: {result:?}").into()),
    }
    assert_unchanged(fixture, expected, disk)
}

enum ExpectedBatchError {
    PendingHistoryRestore,
    MixedEditAndHistory,
}

fn assert_unchanged(fixture: &Fixture, expected: &State, disk: &[u8]) -> TestResult {
    let shared = fixture.host.shared();
    let actual = shared.borrow();
    assert_eq!(actual.snapshot(), expected.snapshot());
    assert_eq!(actual.history.undo_len(), expected.history.undo_len());
    assert_eq!(actual.history.redo_len(), expected.history.redo_len());
    assert_eq!(
        actual.pending_history_restore,
        expected.pending_history_restore
    );
    assert_eq!(actual.saved_revision, expected.saved_revision);
    assert_eq!(actual.pending_save_revision, expected.pending_save_revision);
    drop(actual);
    assert_eq!(
        fixture.host.last_effect_error().as_deref(),
        Some("preserved notice")
    );
    assert_eq!(fs::read(&fixture.path)?, disk);
    Ok(())
}

fn undo() -> TextSurfaceEvent {
    TextSurfaceEvent::HistoryRequested(TextSurfaceHistoryOperation::Undo)
}

fn command(id: &str) -> CommandChromeToolbarEvent {
    CommandChromeToolbarEvent::CommandActivated {
        action_id: id.into(),
    }
}
