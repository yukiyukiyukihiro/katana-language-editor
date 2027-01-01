use super::*;
use katana_language_editor::editing::EditTransaction;

const BODY: &str = "日本語⭐️";

fn select(host: &FunctionalEditorHost, value: ByteSelection) -> Result<(), HostError> {
    host.shared().borrow_mut().move_selection(value)
}

fn replace(host: &FunctionalEditorHost, text: &str) -> Result<(), HostError> {
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    let next = EditTransaction::new(
        &state.snapshot,
        text,
        ByteSelection::new(text.len(), text.len()),
    )?;
    state.apply_transaction(next)
}

#[test]
fn reverse_selection_and_repeated_restore_preserve_all_other_document_state()
-> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document(BODY, false)?;
    select(&host, ByteSelection::new(BODY.len(), 0))?;
    let point = host.capture_history_selection()?;
    assert_eq!(point.text(), BODY);
    select(&host, ByteSelection::new(0, BODY.len()))?;
    let before = host.state();
    host.restore_history_selection(&point, before.revision)?;
    let mut expected = before;
    expected.selection = point.selection();
    assert_eq!(host.state(), expected);
    host.restore_history_selection(&point, expected.revision)?;
    assert_eq!(host.state(), expected);
    Ok(())
}

#[test]
fn another_document_with_identical_body_rejects_the_point_without_changes() -> Result<(), HostError>
{
    let first = FunctionalEditorHost::with_document(BODY, false)?;
    let second = FunctionalEditorHost::with_document(BODY, false)?;
    let point = first.capture_history_selection()?;
    let before = second.state();
    assert!(matches!(
        second.restore_history_selection(&point, before.revision),
        Err(HostError::HistoryDocumentChanged)
    ));
    assert_eq!(second.state(), before);
    Ok(())
}

#[test]
fn body_must_match_and_revision_must_be_fresh_even_after_body_undo() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document(BODY, false)?;
    let point = host.capture_history_selection()?;
    let original = host.state();
    replace(&host, "changed")?;
    let changed = host.state();
    assert!(matches!(
        host.restore_history_selection(&point, changed.revision),
        Err(HostError::HistoryBodyChanged)
    ));
    assert_eq!(host.state(), changed);
    host.shared().borrow_mut().undo()?;
    let undone = host.state();
    assert!(matches!(
        host.restore_history_selection(&point, original.revision),
        Err(HostError::StaleRevision { .. })
    ));
    assert_eq!(host.state(), undone);
    host.restore_history_selection(&point, undone.revision)?;
    assert_eq!(host.state(), undone);
    assert_eq!(host.capture_history_selection()?, point);
    Ok(())
}

#[test]
fn readonly_document_rejects_without_mutation() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document(BODY, true)?;
    let point = host.capture_history_selection()?;
    let before = host.state();
    assert!(matches!(
        host.restore_history_selection(&point, before.revision),
        Err(HostError::Editing(EditingError::ReadOnly))
    ));
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn capture_and_restore_borrow_conflicts_are_typed_and_nonmutating() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document(BODY, false)?;
    let point = host.capture_history_selection()?;
    let before = host.state();
    let shared = host.shared();
    let guard = shared.borrow_mut();
    assert!(matches!(
        host.capture_history_selection(),
        Err(HostError::StateBorrowConflict)
    ));
    assert!(matches!(
        host.restore_history_selection(&point, before.revision),
        Err(HostError::StateBorrowConflict)
    ));
    drop(guard);
    assert_eq!(host.state(), before);
    Ok(())
}
