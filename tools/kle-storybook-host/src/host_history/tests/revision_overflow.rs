use super::*;

pub(super) fn run() -> Result<(), EditingError> {
    redo_overflow()?;
    undo_overflow()
}

fn redo_overflow() -> Result<(), EditingError> {
    let (mut actual, mut legacy) = (HostHistory::new(), EditingHistory::new());
    let doc = snapshot("a", ByteSelection::new(1, 1), u64::MAX - 2, false)?;
    let edit = EditTransaction::new(&doc, "b", ByteSelection::new(1, 1))?;
    let edited = actual.apply(&doc, edit.clone())?;
    assert_eq!(edited, legacy.apply(&doc, edit)?);
    let undone = actual.undo(&edited)?;
    assert_eq!(undone, legacy.undo(&edited)?);
    assert_eq!(actual.redo(&undone), Err(EditingError::RevisionOverflow));
    assert_eq!(legacy.redo(&undone), Err(EditingError::RevisionOverflow));
    super::counts(&actual, &legacy);
    Ok(())
}

fn undo_overflow() -> Result<(), EditingError> {
    let (mut actual, mut legacy) = (HostHistory::new(), EditingHistory::new());
    let doc = snapshot("a", ByteSelection::new(1, 1), u64::MAX - 1, false)?;
    let edit = EditTransaction::new(&doc, "b", ByteSelection::new(1, 1))?;
    let edited = actual.apply(&doc, edit.clone())?;
    assert_eq!(edited, legacy.apply(&doc, edit)?);
    assert_eq!(actual.undo(&edited), Err(EditingError::RevisionOverflow));
    assert_eq!(legacy.undo(&edited), Err(EditingError::RevisionOverflow));
    super::counts(&actual, &legacy);
    Ok(())
}
