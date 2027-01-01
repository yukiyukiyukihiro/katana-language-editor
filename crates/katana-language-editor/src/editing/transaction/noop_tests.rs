use super::super::{
    ByteSelection, DocumentSnapshot, EditTransaction, EditingError, EditingHistory,
};

#[test]
fn noop_selection_forward_and_reverse_keep_revision() -> Result<(), EditingError> {
    let before = DocumentSnapshot::new("alpha", ByteSelection::new(1, 1), 7, false)?;
    let forward = EditTransaction::new(&before, "alpha", ByteSelection::new(2, 4))?;
    let selected = forward.apply(&before)?;
    assert_eq!(selected.text(), "alpha");
    assert_eq!(selected.selection(), ByteSelection::new(2, 4));
    assert_eq!(selected.revision(), 7);
    assert!(std::sync::Arc::ptr_eq(&before.text, &selected.text));

    let reverse = EditTransaction::new(&selected, "alpha", ByteSelection::new(4, 2))?;
    let reversed = reverse.apply(&selected)?;
    assert_eq!(reversed.text(), "alpha");
    assert_eq!(reversed.selection(), ByteSelection::new(4, 2));
    assert_eq!(reversed.revision(), 7);
    Ok(())
}

#[test]
fn noop_selection_succeeds_at_max_revision() -> Result<(), EditingError> {
    let before = DocumentSnapshot::new("same", ByteSelection::new(0, 0), u64::MAX, false)?;
    let transaction = EditTransaction::new(&before, "same", ByteSelection::new(1, 3))?;
    let after = transaction.apply(&before)?;
    assert_eq!(after.text(), "same");
    assert_eq!(after.selection(), ByteSelection::new(1, 3));
    assert_eq!(after.revision(), u64::MAX);
    Ok(())
}

#[test]
fn noop_selection_preserves_redo_and_redo_restores_selection() -> Result<(), EditingError> {
    let before = DocumentSnapshot::new("old", ByteSelection::new(1, 2), 0, false)?;
    let mut history = EditingHistory::new();
    let changed = history.apply(
        &before,
        EditTransaction::new(&before, "new", ByteSelection::new(3, 3))?,
    )?;
    let undone = history.undo(&changed)?;
    assert_eq!(history.redo_len(), 1);

    let moved = history.apply(
        &undone,
        EditTransaction::new(&undone, "old", ByteSelection::new(0, 2))?,
    )?;
    assert_eq!(moved.revision(), undone.revision());
    assert_eq!(history.redo_len(), 1);

    let redone = history.redo(&moved)?;
    assert_eq!(redone.text(), "new");
    assert_eq!(redone.selection(), ByteSelection::new(3, 3));
    Ok(())
}

#[test]
fn same_text_snippet_replacement_does_not_enter_history() -> Result<(), EditingError> {
    let before = DocumentSnapshot::new("same", ByteSelection::new(0, 4), 5, false)?;
    let mut history = EditingHistory::new();
    let after = history.apply(
        &before,
        EditTransaction::replace_selection(&before, "same")?,
    )?;
    assert_eq!(after.text(), "same");
    assert_eq!(after.selection(), ByteSelection::new(4, 4));
    assert_eq!(after.revision(), 5);
    assert_eq!(history.undo_len(), 0);
    assert_eq!(history.redo_len(), 0);
    Ok(())
}
