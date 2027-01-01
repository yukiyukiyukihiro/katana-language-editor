use crate::host::State;
use crate::{
    host::{FunctionalEditorHost, HostError},
    search::SearchState,
};
use katana_language_editor::editing::{
    ByteSelection, DocumentSnapshot, EditTransaction, EditingError,
};

#[test]
fn fresh_undo_and_redo_leave_document_unchanged() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("語", false)?;
    let mut state = host.shared().borrow_mut().clone();
    state.search = Some(SearchState {
        query: "語".to_owned(),
        ..SearchState::default()
    });
    state.refresh_search()?;
    let before = state.snapshot.clone();
    let results = state.search_results.clone();
    let dirty = state.is_dirty();

    state.undo()?;
    state.redo()?;

    assert_eq!(state.snapshot, before);
    assert_eq!(state.history.undo_len(), 0);
    assert_eq!(state.history.redo_len(), 0);
    assert_eq!(state.search_results, results);
    assert_eq!(state.is_dirty(), dirty);
    Ok(())
}

#[test]
fn exhausted_undo_and_redo_are_noops_and_success_refreshes_search() -> Result<(), HostError> {
    let mut state = edited_state()?;
    assert_undo_cycle(&mut state)?;
    assert_redo_cycle(&mut state)?;
    Ok(())
}

fn edited_state() -> Result<State, HostError> {
    let host = FunctionalEditorHost::with_document("語", false)?;
    let mut state = host.shared().borrow_mut().clone();
    state.search = Some(SearchState {
        query: "語".to_owned(),
        ..SearchState::default()
    });
    state.refresh_search()?;
    let transaction = EditTransaction::new(state.snapshot(), "文", ByteSelection::new(3, 3))?;
    state.apply_transaction(transaction)?;
    assert_eq!(search_revision(&state), Some(state.snapshot.revision()));
    assert!(state.is_dirty());
    Ok(state)
}

fn assert_undo_cycle(state: &mut State) -> Result<(), HostError> {
    let edited = state.snapshot.clone();
    state.undo()?;
    assert_eq!(state.snapshot.text(), "語");
    assert_eq!(state.snapshot.selection(), ByteSelection::new(3, 3));
    assert_eq!(state.snapshot.revision(), edited.revision() + 1);
    assert_eq!(search_revision(state), Some(state.snapshot.revision()));
    assert!(state.is_dirty());
    let undone = state.snapshot.clone();
    state.undo()?;
    assert_eq!(state.snapshot, undone);
    assert_eq!(state.history.undo_len(), 0);
    assert_eq!(state.history.redo_len(), 1);
    Ok(())
}

fn assert_redo_cycle(state: &mut State) -> Result<(), HostError> {
    let undone = state.snapshot.clone();
    state.redo()?;
    assert_eq!(state.snapshot.text(), "文");
    assert_eq!(state.snapshot.selection(), ByteSelection::new(3, 3));
    assert_eq!(state.snapshot.revision(), undone.revision() + 1);
    assert_eq!(search_revision(state), Some(state.snapshot.revision()));
    assert!(state.is_dirty());
    let redone = state.snapshot.clone();
    state.redo()?;
    assert_eq!(state.snapshot, redone);
    assert_eq!(state.history.undo_len(), 1);
    assert_eq!(state.history.redo_len(), 0);
    Ok(())
}

fn search_revision(state: &State) -> Option<u64> {
    state
        .search_results
        .as_ref()
        .map(|results| results.revision())
}

#[test]
fn stale_history_is_not_converted_to_empty_history_noop() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("語", false)?;
    let mut state = host.shared().borrow_mut().clone();
    let original = state.snapshot.clone();
    let transaction = EditTransaction::new(&original, "文", ByteSelection::new(3, 3))?;
    state.apply_transaction(transaction)?;
    let current = state.snapshot.clone();
    state.snapshot = DocumentSnapshot::new(
        current.text(),
        current.selection(),
        current.revision() + 1,
        false,
    )?;

    assert!(matches!(
        state.undo(),
        Err(HostError::Editing(EditingError::StaleRevision { .. }))
    ));
    Ok(())
}
