use super::*;

pub(super) fn selection_and_undo() -> Result<(), EditingError> {
    let (mut actual, mut legacy, mut doc) = (
        HostHistory::new(),
        EditingHistory::new(),
        snapshot("abc", ByteSelection::new(0, 2), 4, false)?,
    );
    let selection = EditTransaction::new(&doc, "abc", ByteSelection::new(2, 0))?;
    assert_eq!(
        actual.apply(&doc, selection.clone()),
        legacy.apply(&doc, selection)
    );
    super::counts(&actual, &legacy);
    let edit = EditTransaction::new(&doc, "abcd", ByteSelection::new(4, 1))?;
    let expected = legacy.apply(&doc, edit.clone())?;
    doc = actual.apply(&doc, edit)?;
    assert_eq!(doc, expected);
    compare_invalid_undos(&mut actual, &mut legacy, &doc)?;
    compare_invalid_apply(&mut actual, &mut legacy, &doc)?;
    assert_eq!(actual.undo(&doc), legacy.undo(&doc));
    super::counts(&actual, &legacy);
    Ok(())
}

fn compare_invalid_undos(
    actual: &mut HostHistory,
    legacy: &mut EditingHistory,
    doc: &DocumentSnapshot,
) -> Result<(), EditingError> {
    let invalid = [
        snapshot("xxxx", ByteSelection::new(0, 0), doc.revision(), false)?,
        snapshot(doc.text(), doc.selection(), doc.revision() + 1, false)?,
        snapshot(doc.text(), doc.selection(), doc.revision(), true)?,
    ];
    for item in &invalid {
        assert_eq!(actual.undo(item), legacy.undo(item));
        super::counts(actual, legacy);
    }
    Ok(())
}

fn compare_invalid_apply(
    actual: &mut HostHistory,
    legacy: &mut EditingHistory,
    doc: &DocumentSnapshot,
) -> Result<(), EditingError> {
    let wrong = snapshot("xxxx", ByteSelection::new(0, 0), doc.revision(), false)?;
    let invalid = EditTransaction::new(&wrong, "y", ByteSelection::new(1, 1))?;
    assert_eq!(
        actual.apply(doc, invalid.clone()),
        legacy.apply(doc, invalid)
    );
    super::counts(actual, legacy);
    Ok(())
}

pub(super) fn redo() -> Result<(), EditingError> {
    let mut actual = HostHistory::new();
    let mut legacy = EditingHistory::new();
    compare_readonly(&mut actual, &mut legacy)?;
    let (undone, mut actual, mut legacy) = edited_then_undone(actual, legacy)?;
    compare_redo_failures(&mut actual, &mut legacy, &undone)?;
    assert_eq!(actual.redo(&undone), legacy.redo(&undone));
    Ok(())
}

fn compare_readonly(
    actual: &mut HostHistory,
    legacy: &mut EditingHistory,
) -> Result<(), EditingError> {
    let readonly = snapshot("a", ByteSelection::new(0, 0), 1, true)?;
    assert_eq!(actual.undo(&readonly), legacy.undo(&readonly));
    assert_eq!(actual.redo(&readonly), legacy.redo(&readonly));
    super::counts(actual, legacy);
    Ok(())
}

fn edited_then_undone(
    mut actual: HostHistory,
    mut legacy: EditingHistory,
) -> Result<(DocumentSnapshot, HostHistory, EditingHistory), EditingError> {
    let doc = snapshot("a", ByteSelection::new(1, 0), 1, false)?;
    let edit = EditTransaction::new(&doc, "ab", ByteSelection::new(2, 0))?;
    let edited = actual.apply(&doc, edit.clone())?;
    assert_eq!(edited, legacy.apply(&doc, edit)?);
    let undone = actual.undo(&edited)?;
    assert_eq!(undone, legacy.undo(&edited)?);
    let selection = EditTransaction::new(&undone, undone.text(), ByteSelection::new(0, 0))?;
    assert_eq!(
        actual.apply(&undone, selection.clone()),
        legacy.apply(&undone, selection)
    );
    super::counts(&actual, &legacy);
    Ok((undone, actual, legacy))
}

fn compare_redo_failures(
    actual: &mut HostHistory,
    legacy: &mut EditingHistory,
    doc: &DocumentSnapshot,
) -> Result<(), EditingError> {
    let invalid = [
        snapshot("x", ByteSelection::new(0, 0), doc.revision(), false)?,
        snapshot(doc.text(), doc.selection(), doc.revision(), true)?,
        snapshot(doc.text(), doc.selection(), doc.revision() + 1, false)?,
    ];
    for item in &invalid {
        assert_eq!(actual.redo(item), legacy.redo(item));
        super::counts(actual, legacy);
    }
    Ok(())
}
