use super::{ByteSelection, DocumentSnapshot, EditTransaction, EditingError, EditingHistory};
use std::sync::Arc;
const SELECTION_REVISION: u64 = 42;

mod history_cycles;

fn snapshot(
    text: &str,
    selection: ByteSelection,
    revision: u64,
) -> Result<DocumentSnapshot, EditingError> {
    DocumentSnapshot::new(text, selection, revision, false)
}

#[test]
fn validates_utf8_boundaries_and_preserves_reversed_selection() -> Result<(), EditingError> {
    assert!(matches!(
        DocumentSnapshot::new("⭐️", ByteSelection::new(1, 0), 0, false),
        Err(EditingError::InvalidByteOffset { .. })
    ));
    let value = snapshot("A⭐️", ByteSelection::new(7, 1), 0)?;
    assert_eq!(value.selection(), ByteSelection::new(7, 1));
    assert_eq!(value.text(), "A⭐️");
    assert_eq!(value.selection().anchor(), 7);
    assert_eq!(value.selection().focus(), 1);
    assert_eq!(value.selection().range(), 1..7);
    assert_eq!(value.read_only(), value.is_read_only());
    Ok(())
}

#[test]
fn with_selection_shares_text_and_preserves_snapshot_state() -> Result<(), EditingError> {
    let original_selection = ByteSelection::new(0, "日".len());
    let selected_range = ByteSelection::new("日本語⭐".len(), "日本".len());
    let original = DocumentSnapshot::new("日本語⭐️", original_selection, SELECTION_REVISION, true)?;
    let selected = original.with_selection(selected_range)?;

    assert!(Arc::ptr_eq(&original.text, &selected.text));
    assert_eq!(selected.text(), original.text());
    assert_eq!(selected.revision(), original.revision());
    assert_eq!(selected.is_read_only(), original.is_read_only());
    assert_eq!(selected.selection(), selected_range);
    assert_eq!(original.selection(), original_selection);
    Ok(())
}

#[test]
fn with_selection_accepts_japanese_and_variation_selector_boundaries() -> Result<(), EditingError> {
    let original = DocumentSnapshot::new(
        "日本⭐️",
        ByteSelection::new(0, 0),
        SELECTION_REVISION,
        false,
    )?;
    let selected_range = ByteSelection::new("日本".len(), "日本⭐".len());
    let selected = original.with_selection(selected_range)?;

    assert_eq!(selected.selection(), selected_range);
    assert_eq!(selected.text(), "日本⭐️");
    Ok(())
}

#[test]
fn with_selection_rejects_out_of_bounds_and_interior_utf8_without_mutation()
-> Result<(), EditingError> {
    let original = DocumentSnapshot::new("⭐️", ByteSelection::new(0, 0), SELECTION_REVISION, true)?;

    assert!(matches!(
        original.with_selection(ByteSelection::new(original.text().len() + 1, 0)),
        Err(EditingError::InvalidByteOffset { .. })
    ));
    assert!(matches!(
        original.with_selection(ByteSelection::new(1, 1)),
        Err(EditingError::InvalidByteOffset { .. })
    ));
    assert_eq!(original.text(), "⭐️");
    assert_eq!(original.selection(), ByteSelection::new(0, 0));
    assert_eq!(original.revision(), SELECTION_REVISION);
    assert!(original.is_read_only());
    Ok(())
}

#[test]
fn rejects_external_revision_drift_with_identical_content_atomically() -> Result<(), EditingError> {
    let original = snapshot("a", ByteSelection::new(1, 1), 0)?;
    let mut history = EditingHistory::new();
    let edited = history.apply(
        &original,
        EditTransaction::new(&original, "b", ByteSelection::new(1, 1))?,
    )?;
    let drifted = snapshot("b", edited.selection(), edited.revision() + 1)?;
    assert!(matches!(
        history.undo(&drifted),
        Err(EditingError::StaleRevision { .. })
    ));
    assert_eq!(history.undo_len(), 1);
    assert_eq!(history.redo_len(), 0);
    let undone = history.undo(&edited)?;
    assert_eq!(undone.text(), "a");
    Ok(())
}

#[test]
fn transaction_is_exact_history_undo_allows_selection_move() -> Result<(), EditingError> {
    let original = snapshot("a", ByteSelection::new(1, 1), 0)?;
    let tx = EditTransaction::new(&original, "b", ByteSelection::new(1, 1))?;
    assert_eq!(
        DocumentSnapshot::new("a", original.selection(), 0, true).and_then(|s| tx.apply(&s)),
        Err(EditingError::ReadOnly)
    );
    let mut history = EditingHistory::new();
    let edited = history.apply(&original, tx.clone())?;
    let moved = snapshot("b", ByteSelection::new(0, 0), 1)?;
    let undone = history.undo(&moved)?;
    assert_eq!(undone.selection(), original.selection());
    assert!(matches!(
        tx.apply(&snapshot("a", ByteSelection::new(0, 0), 0)?),
        Err(EditingError::PreimageMismatch)
    ));
    assert_eq!(history.undo_len(), 0);
    assert_eq!(history.redo_len(), 1);
    assert!(matches!(
        tx.apply(&snapshot("a", original.selection(), 2)?),
        Err(EditingError::StaleRevision { .. })
    ));
    assert_eq!(edited.text(), "b");
    Ok(())
}

#[test]
fn text_drift_and_history_errors_preserve_entries() -> Result<(), EditingError> {
    let original = snapshot("a", ByteSelection::new(1, 1), 0)?;
    let mut history = EditingHistory::new();
    let edited = history.apply(
        &original,
        EditTransaction::new(&original, "b", ByteSelection::new(1, 1))?,
    )?;
    let drifted_text = snapshot("c", ByteSelection::new(0, 0), edited.revision())?;
    assert!(matches!(
        history.undo(&drifted_text),
        Err(EditingError::PreimageMismatch)
    ));
    let read_only = DocumentSnapshot::new("b", ByteSelection::new(0, 0), edited.revision(), true)?;
    assert_eq!(history.undo(&read_only), Err(EditingError::ReadOnly));
    let wrong_revision = snapshot("b", ByteSelection::new(0, 0), edited.revision() + 1)?;
    assert!(matches!(
        history.undo(&wrong_revision),
        Err(EditingError::StaleRevision { .. })
    ));
    assert_eq!(history.undo_len(), 1);
    assert_eq!(history.redo_len(), 0);
    Ok(())
}

#[test]
fn revision_overflow_does_not_mutate_history_or_snapshot() -> Result<(), EditingError> {
    let last = snapshot("a", ByteSelection::new(0, 0), u64::MAX)?;
    let tx = EditTransaction::new(&last, "b", ByteSelection::new(0, 0))?;
    let mut history = EditingHistory::new();
    assert_eq!(
        history.apply(&last, tx),
        Err(EditingError::RevisionOverflow)
    );
    assert_eq!(history.undo_len(), 0);
    assert_eq!(last.text(), "a");

    let before_last = snapshot("a", ByteSelection::new(0, 0), u64::MAX - 1)?;
    let mut history = EditingHistory::new();
    let last = history.apply(
        &before_last,
        EditTransaction::new(&before_last, "b", ByteSelection::new(0, 0))?,
    )?;
    assert_eq!(last.revision(), u64::MAX);
    assert_eq!(history.undo(&last), Err(EditingError::RevisionOverflow));
    assert_eq!(history.undo_len(), 1);
    assert_eq!(history.redo_len(), 0);
    Ok(())
}
