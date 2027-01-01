use super::{CHANGED, INITIAL, State, TestResult, empty, prepare};
use crate::FunctionalEditorHost;
use katana_language_editor::editing::{ByteSelection, EditTransaction};
use std::path::Path;

fn dirty_memory() -> TestResult<State> {
    let host = FunctionalEditorHost::with_document(INITIAL, false)?;
    let mut state = host.shared().try_borrow()?.clone();
    let transaction = EditTransaction::new(
        state.snapshot(),
        CHANGED,
        ByteSelection::new(CHANGED.len(), CHANGED.len()),
    )?;
    state.apply_transaction(transaction)?;
    assert!(state.is_dirty());
    Ok(state)
}

#[test]
fn typed_virtual_save_marks_memory_clean_without_edit_or_storage_request() -> TestResult {
    let mut state = dirty_memory()?;
    let before = state.clone();
    prepare(&state, Path::new("Katana://Other"), empty())?
        .commit(&mut state, super::super::super::SessionOwner::Standalone)?;
    assert_eq!(state.snapshot(), before.snapshot());
    assert_eq!(state.history.undo_len(), before.history.undo_len());
    assert_eq!(state.history.redo_len(), before.history.redo_len());
    super::assert_history_moves_unchanged(&state, &before)?;
    assert_eq!(state.saved_revision, state.snapshot.revision());
    assert!(!state.is_dirty());
    assert!(!state.storage.can_save());
    assert!(!state.storage.has_pending_save());
    assert_eq!(state.pending_save_revision, None);
    Ok(())
}

#[test]
fn typed_global_save_clean_memory_is_noop_without_configured_storage() -> TestResult {
    let host = FunctionalEditorHost::with_document(INITIAL, false)?;
    let mut state = host.shared().try_borrow()?.clone();
    let before = state.clone();
    prepare(&state, Path::new("unconfigured.md"), empty())?
        .commit(&mut state, super::super::super::SessionOwner::Standalone)?;
    super::super::assert_state_unchanged(&state, &before);
    assert!(!state.is_dirty());
    Ok(())
}

#[test]
fn typed_global_save_dirty_memory_rejects_unconfigured_file_path() -> TestResult {
    let state = dirty_memory()?;
    let before = state.clone();
    let error = prepare(&state, Path::new("unconfigured.md"), empty())
        .err()
        .ok_or("dirty memory saved without storage")?;
    assert!(matches!(
        error.downcast_ref::<crate::HostError>(),
        Some(crate::HostError::Storage(crate::StorageError::Unconfigured))
    ));
    super::super::assert_state_unchanged(&state, &before);
    Ok(())
}
