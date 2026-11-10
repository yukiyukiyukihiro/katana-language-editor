use super::{
    ByteSelection, DocumentSnapshot, EditTransaction, EditingError, EditingHistory, snapshot,
};

fn moved_selection(current: &DocumentSnapshot) -> Result<DocumentSnapshot, EditingError> {
    snapshot(current.text(), ByteSelection::new(0, 0), current.revision())
}

#[test]
fn multi_step_undo_redo_cycles_rebase_only_within_history() -> Result<(), EditingError> {
    const UNDO_REVISION: u64 = 6;
    const REDO_REVISION: u64 = 9;
    const FINAL_REVISION: u64 = 12;
    let mut current = snapshot("a", ByteSelection::new(1, 1), 0)?;
    let mut history = EditingHistory::new();
    for text in ["b", "c", "d"] {
        let tx = EditTransaction::new(&current, text, ByteSelection::new(1, 1))?;
        current = history.apply(&current, tx)?;
    }
    for text in ["c", "b", "a"] {
        current = history.undo(&moved_selection(&current)?)?;
        assert_eq!(current.text(), text);
    }
    assert_eq!(current.revision(), UNDO_REVISION);
    for text in ["b", "c", "d"] {
        current = history.redo(&moved_selection(&current)?)?;
        assert_eq!(current.text(), text);
    }
    assert_eq!(current.revision(), REDO_REVISION);
    for text in ["c", "b", "a"] {
        current = history.undo(&current)?;
        assert_eq!(current.text(), text);
    }
    assert_eq!(current.revision(), FINAL_REVISION);
    Ok(())
}

#[test]
fn undo_and_redo_rebase_only_the_transient_preselection() -> Result<(), EditingError> {
    let original = snapshot("a", ByteSelection::new(1, 1), 0)?;
    let mut history = EditingHistory::new();
    let edited = history.apply(
        &original,
        EditTransaction::new(&original, "b", ByteSelection::new(0, 1))?,
    )?;
    let moved_after = snapshot("b", ByteSelection::new(0, 0), edited.revision())?;
    let undone = history.undo(&moved_after)?;
    assert_eq!(undone.selection(), original.selection());
    let moved_before = snapshot("a", ByteSelection::new(0, 0), undone.revision())?;
    let redone = history.redo(&moved_before)?;
    assert_eq!(redone.selection(), ByteSelection::new(0, 1));
    let moved_again = snapshot("b", ByteSelection::new(1, 1), redone.revision())?;
    let undone_again = history.undo(&moved_again)?;
    assert_eq!(undone_again.selection(), original.selection());
    Ok(())
}

#[test]
fn undo_redo_branch_and_noop_behave_atomically() -> Result<(), EditingError> {
    let a = snapshot("a", ByteSelection::new(1, 1), 0)?;
    let mut history = EditingHistory::new();
    let noop = EditTransaction::new(&a, "a", a.selection())?;
    assert_eq!(history.apply(&a, noop)?, a);
    assert_eq!(history.undo_len(), 0);
    let b = history.apply(&a, EditTransaction::new(&a, "b", ByteSelection::new(0, 1))?)?;
    let a2 = history.undo(&b)?;
    assert_eq!((a2.text(), a2.selection()), ("a", ByteSelection::new(1, 1)));
    let b2 = history.redo(&a2)?;
    assert_eq!(b2.text(), "b");
    let a3 = history.undo(&b2)?;
    let c = history.apply(&a3, EditTransaction::new(&a3, "c", a3.selection())?)?;
    assert_eq!(history.redo_len(), 0);
    assert_eq!(c.text(), "c");
    Ok(())
}

#[test]
fn multi_step_history_restores_forward_and_reversed_selections() -> Result<(), EditingError> {
    let backward = ByteSelection::new(1, 0);
    let forward = ByteSelection::new(0, 1);
    let mut current = snapshot("a", backward, 0)?;
    let mut history = EditingHistory::new();
    for (text, selection) in [("b", forward), ("c", backward)] {
        let transaction = EditTransaction::new(&current, text, selection)?;
        current = history.apply(&current, transaction)?;
    }
    for expected in [("b", forward), ("a", backward)] {
        current = history.undo(&moved_selection(&current)?)?;
        assert_eq!((current.text(), current.selection()), expected);
    }
    for expected in [("b", forward), ("c", backward)] {
        current = history.redo(&moved_selection(&current)?)?;
        assert_eq!((current.text(), current.selection()), expected);
    }
    Ok(())
}
