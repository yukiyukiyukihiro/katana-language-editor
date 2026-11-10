use super::*;

fn full_history() -> Result<(HostHistory, DocumentSnapshot), EditingError> {
    let mut history = HostHistory::new();
    let mut doc = snapshot("", ByteSelection::new(0, 0), 0, false)?;
    for index in 0..105 {
        let text = index.to_string();
        let edit = EditTransaction::new(&doc, &text, ByteSelection::new(text.len(), text.len()))?;
        doc = history.apply(&doc, edit)?;
    }
    Ok((history, doc))
}

pub(super) fn run() -> Result<(), EditingError> {
    let (mut history, mut doc) = full_history()?;
    assert_eq!(history.undo_len(), 99);
    for _ in 0..99 {
        doc = history.undo(&doc)?;
    }
    assert_eq!(history.undo_len(), 0);
    assert_eq!(history.redo_len(), 99);
    assert_eq!(history.undo(&doc), Err(EditingError::EmptyHistory));
    assert_eq!(doc.text(), "5");
    assert_eq!(doc.selection(), ByteSelection::new(1, 1));
    Ok(())
}

#[test]
fn capacity_branch_and_clone_keep_independent_timelines() -> Result<(), EditingError> {
    let (mut history, mut doc) = full_history()?;
    for _ in 0..3 {
        doc = history.undo(&doc)?;
    }
    assert_eq!((history.undo_len(), history.redo_len()), (96, 3));
    let mut original = history.clone();
    let original_doc = doc.clone();
    let before_branch = doc.with_selection(ByteSelection::new(0, doc.text().len()))?;
    let edit = EditTransaction::new(&before_branch, "branch", ByteSelection::new(0, 6))?;
    let branched = history.apply(&before_branch, edit)?;
    assert_eq!((history.undo_len(), history.redo_len()), (97, 0));
    assert_eq!(history.redo(&branched), Err(EditingError::EmptyHistory));
    let undone = history.undo(&branched)?;
    assert_eq!(undone.text(), before_branch.text());
    assert_eq!(undone.selection(), before_branch.selection());
    assert_eq!(original.redo(&original_doc)?.text(), "102");
    assert_eq!((original.undo_len(), original.redo_len()), (97, 2));
    assert_eq!(history.redo(&undone)?.text(), "branch");
    Ok(())
}
