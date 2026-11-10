use super::super::{
    ByteSelection, DocumentSnapshot, EditTransaction, EditingError, EditingHistory,
};

#[test]
fn replaces_forward_selection_with_exact_ascii_and_selection() -> Result<(), EditingError> {
    let before = DocumentSnapshot::new("alpha omega", ByteSelection::new(6, 11), 4, false)?;
    let after = EditTransaction::replace_selection(&before, "beta")?.apply(&before)?;
    assert_eq!(after.text(), "alpha beta");
    assert_eq!(after.selection(), ByteSelection::new(10, 10));
    assert_eq!(after.revision(), 5);
    Ok(())
}

#[test]
fn replaces_reversed_selection_with_exact_unicode_and_byte_selection() -> Result<(), EditingError> {
    let before = DocumentSnapshot::new("前old後", ByteSelection::new(6, 3), 8, false)?;
    let after = EditTransaction::replace_selection(&before, "日本語⭐️")?.apply(&before)?;
    assert_eq!(after.text(), "前日本語⭐️後");
    let insertion_end = "前日本語⭐️".len();
    assert_eq!(
        after.selection(),
        ByteSelection::new(insertion_end, insertion_end)
    );
    assert_eq!(after.revision(), 9);
    Ok(())
}

#[test]
fn empty_snippet_removes_selection_and_empty_range_is_noop() -> Result<(), EditingError> {
    let selected = DocumentSnapshot::new("abc", ByteSelection::new(1, 2), 0, false)?;
    let removed = EditTransaction::replace_selection(&selected, "")?.apply(&selected)?;
    assert_eq!(removed.text(), "ac");
    assert_eq!(removed.selection(), ByteSelection::new(1, 1));
    assert_eq!(removed.revision(), 1);
    let empty = DocumentSnapshot::new("abc", ByteSelection::new(2, 2), 3, false)?;
    let unchanged = EditTransaction::replace_selection(&empty, "")?.apply(&empty)?;
    assert_eq!(unchanged.text(), "abc");
    assert_eq!(unchanged.selection(), ByteSelection::new(2, 2));
    assert_eq!(unchanged.revision(), 3);
    Ok(())
}

#[test]
fn readonly_is_rejected_before_building_a_transaction() -> Result<(), EditingError> {
    let readonly = DocumentSnapshot::new("abc", ByteSelection::new(1, 2), 0, true)?;
    assert_eq!(
        EditTransaction::replace_selection(&readonly, "x"),
        Err(EditingError::ReadOnly)
    );
    Ok(())
}

#[test]
fn stale_snapshot_is_rejected_by_apply() -> Result<(), EditingError> {
    let before = DocumentSnapshot::new("abc", ByteSelection::new(1, 2), 2, false)?;
    let transaction = EditTransaction::replace_selection(&before, "x")?;
    let stale = DocumentSnapshot::new("abc", ByteSelection::new(1, 2), 3, false)?;
    assert_eq!(
        transaction.apply(&stale),
        Err(EditingError::StaleRevision {
            expected: 2,
            actual: 3
        })
    );
    Ok(())
}

#[test]
fn revision_overflow_returns_typed_error() -> Result<(), EditingError> {
    let before = DocumentSnapshot::new("abc", ByteSelection::new(1, 2), u64::MAX, false)?;
    let transaction = EditTransaction::replace_selection(&before, "x")?;
    assert_eq!(
        transaction.apply(&before),
        Err(EditingError::RevisionOverflow)
    );
    Ok(())
}

#[test]
fn replacement_round_trips_through_history() -> Result<(), EditingError> {
    let before = DocumentSnapshot::new("前old後", ByteSelection::new(6, 3), 0, false)?;
    let mut history = EditingHistory::new();
    let inserted = history.apply(&before, EditTransaction::replace_selection(&before, "新")?)?;
    assert_eq!(inserted.text(), "前新後");
    let insertion_end = "前新".len();
    assert_eq!(
        inserted.selection(),
        ByteSelection::new(insertion_end, insertion_end)
    );
    let undone = history.undo(&inserted)?;
    assert_eq!(undone.text(), "前old後");
    assert_eq!(undone.selection(), ByteSelection::new(6, 3));
    let redone = history.redo(&undone)?;
    assert_eq!(redone.text(), "前新後");
    assert_eq!(
        redone.selection(),
        ByteSelection::new(insertion_end, insertion_end)
    );
    Ok(())
}
