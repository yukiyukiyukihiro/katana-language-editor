use super::HistoryOwner;
use crate::host::HostError;
use katana_language_editor::editing::{
    ByteSelection, DocumentSnapshot, EditTransaction, EditingError,
};

#[path = "root_tests.rs"]
mod root_tests;

#[test]
fn direct_owner_preserves_history_and_redo_after_failure() -> Result<(), Box<dyn std::error::Error>>
{
    let before = DocumentSnapshot::new("a", ByteSelection::new(1, 1), 0, false)?;
    let mut owner = HistoryOwner::default();
    let after = owner.apply(
        &before,
        EditTransaction::new(&before, "ab", ByteSelection::new(2, 2))?,
    )?;
    assert_eq!((owner.undo_len(), owner.redo_len()), (1, 0));
    let (undone, ui) = owner.move_history(&after, false)?;
    assert!(ui.is_none());
    assert_eq!(undone.text(), "a");
    assert_eq!((owner.undo_len(), owner.redo_len()), (0, 1));
    assert!(matches!(
        owner.move_history(&after, true),
        Err(HostError::Editing(EditingError::StaleRevision { .. }))
    ));
    assert_eq!((owner.undo_len(), owner.redo_len()), (0, 1));
    assert_eq!(owner.move_history(&undone, true)?.0.text(), "ab");
    Ok(())
}

#[test]
fn direct_empty_history_keeps_exact_editing_error() -> Result<(), Box<dyn std::error::Error>> {
    let before = DocumentSnapshot::new("a", ByteSelection::new(1, 1), 0, false)?;
    let mut owner = HistoryOwner::default();
    assert!(matches!(
        owner.move_history(&before, false),
        Err(HostError::Editing(EditingError::EmptyHistory))
    ));
    assert_eq!((owner.undo_len(), owner.redo_len()), (0, 0));
    Ok(())
}
