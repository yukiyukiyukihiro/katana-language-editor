use super::{
    CHANGED, INITIAL, PreparedBatch, SessionCandidate, State, TestResult, assert_state_unchanged,
    dirty_file_state, save_batch,
};
use crate::global_operation::GlobalOperationRequest;
use crate::{HostError, WorkspaceGlobalOperation, event_batch::EventBatch};
use std::{fs, path::Path};

#[path = "global/readonly.rs"]
mod readonly;
#[path = "global/virtual_save.rs"]
mod virtual_save;

fn prepare(state: &State, path: &Path, batch: EventBatch) -> TestResult<PreparedBatch> {
    let request = GlobalOperationRequest::for_document(WorkspaceGlobalOperation::Save, path)
        .ok_or("Save operation unavailable")?;
    Ok(PreparedBatch::prepare_observed(
        state,
        batch,
        None,
        SessionCandidate::Standalone,
        crate::effects::BatchOptions::new(None, None).with_global_operation(request),
    )?)
}

fn empty() -> EventBatch {
    EventBatch {
        text: Vec::new(),
        toolbar: Vec::new(),
        search: Vec::new(),
    }
}

#[test]
fn typed_global_save_drop_keeps_document_history_and_real_file() -> TestResult {
    let (_directory, path, state) = dirty_file_state()?;
    let before = state.clone();
    let prepared = prepare(&state, &path, empty())?;
    assert_state_unchanged(&state, &before);
    assert_eq!(fs::read_to_string(&path)?, INITIAL);
    drop(prepared);
    assert_state_unchanged(&state, &before);
    assert_eq!(fs::read_to_string(path)?, INITIAL);
    Ok(())
}

#[test]
fn typed_global_save_commits_io_without_editing_source_or_history() -> TestResult {
    let (_directory, path, mut state) = dirty_file_state()?;
    let before = state.clone();
    prepare(&state, &path, empty())?.commit(&mut state, super::super::SessionOwner::Standalone)?;
    assert_eq!(state.snapshot(), before.snapshot());
    assert_eq!(state.history.undo_len(), before.history.undo_len());
    assert_eq!(state.history.redo_len(), before.history.redo_len());
    assert_history_moves_unchanged(&state, &before)?;
    assert_eq!(fs::read_to_string(path)?, CHANGED);
    assert!(!state.is_dirty());
    assert!(!state.storage.has_pending_save());
    assert_eq!(state.pending_save_revision, None);
    Ok(())
}

fn assert_history_moves_unchanged(actual: &State, expected: &State) -> TestResult {
    let mut actual_history = actual.history.clone();
    let mut expected_history = expected.history.clone();
    let mut actual_snapshot = actual.snapshot.clone();
    let mut expected_snapshot = expected.snapshot.clone();
    let count = expected.history.undo_len();
    assert!(count > 0);
    for redo in [false, true] {
        for _ in 0..count {
            let (next_actual, actual_ui) = actual_history.move_history(&actual_snapshot, redo)?;
            let (next_expected, expected_ui) =
                expected_history.move_history(&expected_snapshot, redo)?;
            assert_eq!(next_actual, next_expected);
            assert!(actual_ui.is_none() && expected_ui.is_none());
            actual_snapshot = next_actual;
            expected_snapshot = next_expected;
        }
    }
    Ok(())
}

#[test]
fn typed_global_save_real_io_failure_does_not_commit_candidate() -> TestResult {
    let (directory, path, mut state) = dirty_file_state()?;
    let before = state.clone();
    let prepared = prepare(&state, &path, empty())?;
    let original = directory.path().join("original.md");
    fs::rename(&path, &original)?;
    fs::create_dir(&path)?;
    assert!(matches!(
        prepared.commit(&mut state, super::super::SessionOwner::Standalone),
        Err(HostError::Storage(crate::StorageError::Io { .. }))
    ));
    assert_state_unchanged(&state, &before);
    assert_eq!(fs::read_to_string(original)?, INITIAL);
    assert!(path.is_dir());
    Ok(())
}

#[test]
fn typed_global_save_rejects_mixed_ui_batch_before_preparing_io() -> TestResult {
    let (_directory, path, state) = dirty_file_state()?;
    let before = state.clone();
    let result = prepare(&state, &path, save_batch());
    let error = result
        .err()
        .ok_or("mixed global and UI operations accepted")?;
    assert!(matches!(
        error.downcast_ref::<HostError>(),
        Some(HostError::UnsupportedEvent)
    ));
    assert_state_unchanged(&state, &before);
    assert_eq!(fs::read_to_string(path)?, INITIAL);
    Ok(())
}

#[test]
fn typed_virtual_save_cannot_mark_a_file_backed_document_clean() -> TestResult {
    let (_directory, path, state) = dirty_file_state()?;
    let before = state.clone();
    let result = prepare(&state, Path::new("Katana://Other"), empty());
    let error = result.err().ok_or("virtual request accepted a real file")?;
    assert!(matches!(
        error.downcast_ref::<HostError>(),
        Some(HostError::UnsupportedEvent)
    ));
    assert_state_unchanged(&state, &before);
    assert_eq!(fs::read_to_string(path)?, INITIAL);
    Ok(())
}
