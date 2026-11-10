use super::*;

pub(super) fn run() -> Result<(), EditingError> {
    let (mut actual, mut legacy, mut doc) = setup()?;
    apply_edits(&mut actual, &mut legacy, &mut doc)?;
    undo_redo_branch(&mut actual, &mut legacy, &mut doc)
}

fn setup() -> Result<(HostHistory, EditingHistory, DocumentSnapshot), EditingError> {
    Ok((
        HostHistory::new(),
        EditingHistory::new(),
        snapshot("abcd", ByteSelection::new(3, 1), 1, false)?,
    ))
}

fn apply_edits(
    actual: &mut HostHistory,
    legacy: &mut EditingHistory,
    doc: &mut DocumentSnapshot,
) -> Result<(), EditingError> {
    for (text, selection) in [
        ("axd", ByteSelection::new(2, 1)),
        ("axyzd", ByteSelection::new(4, 2)),
    ] {
        let edit = EditTransaction::new(doc, text, selection)?;
        let expected = legacy.apply(doc, edit.clone())?;
        *doc = actual.apply(doc, edit)?;
        assert_eq!(*doc, expected);
        super::counts(actual, legacy);
    }
    Ok(())
}

fn undo_redo_branch(
    actual: &mut HostHistory,
    legacy: &mut EditingHistory,
    doc: &mut DocumentSnapshot,
) -> Result<(), EditingError> {
    *doc = doc.with_selection(ByteSelection::new(0, 0))?;
    let expected = legacy.undo(doc)?;
    *doc = actual.undo(doc)?;
    assert_eq!(*doc, expected);
    assert_eq!(doc.selection(), ByteSelection::new(2, 1));
    super::counts(actual, legacy);
    *doc = doc.with_selection(ByteSelection::new(3, 3))?;
    let expected = legacy.redo(doc)?;
    *doc = actual.redo(doc)?;
    assert_eq!(*doc, expected);
    assert_eq!(doc.selection(), ByteSelection::new(4, 2));
    super::counts(actual, legacy);
    branch(actual, legacy, doc)
}

fn branch(
    actual: &mut HostHistory,
    legacy: &mut EditingHistory,
    doc: &mut DocumentSnapshot,
) -> Result<(), EditingError> {
    let expected = legacy.undo(doc)?;
    *doc = actual.undo(doc)?;
    assert_eq!(*doc, expected);
    let edit = EditTransaction::new(doc, "branch", ByteSelection::new(6, 0))?;
    let expected = legacy.apply(doc, edit.clone())?;
    *doc = actual.apply(doc, edit)?;
    assert_eq!(*doc, expected);
    super::counts(actual, legacy);
    assert_eq!(actual.redo(doc), legacy.redo(doc));
    Ok(())
}
