use super::{
    CHANGED, INITIAL, State, TestResult, assert_state_unchanged, dirty_file_state, empty, prepare,
};
use crate::HostError;
use katana_language_editor::editing::{DocumentSnapshot, EditingError};
use std::{fs, path::PathBuf};

fn dirty_readonly_file() -> TestResult<(tempfile::TempDir, PathBuf, State)> {
    let (directory, path, mut state) = dirty_file_state()?;
    /* WHY: dirtyかつread-onlyの初期snapshotで、Saveが編集を行わないことを検査する。 */
    state.snapshot = DocumentSnapshot::new(
        state.snapshot.text(),
        state.snapshot.selection(),
        state.snapshot.revision(),
        true,
    )?;
    assert!(state.is_dirty());
    assert!(state.snapshot.is_read_only());
    Ok((directory, path, state))
}

#[test]
fn typed_global_save_dirty_readonly_file_persists_without_editing() -> TestResult {
    let (_directory, path, mut state) = dirty_readonly_file()?;
    let before = state.clone();
    prepare(&state, &path, empty())?
        .commit(&mut state, super::super::super::SessionOwner::Standalone)?;
    assert_eq!(state.snapshot(), before.snapshot());
    assert_eq!(state.history.undo_len(), before.history.undo_len());
    assert_eq!(state.history.redo_len(), before.history.redo_len());
    assert_eq!(state.saved_revision, state.snapshot.revision());
    assert!(!state.is_dirty());
    assert!(!state.storage.has_pending_save());
    assert_eq!(fs::read_to_string(path)?, CHANGED);
    Ok(())
}

#[test]
fn ordinary_prepare_save_still_rejects_dirty_readonly_file() -> TestResult {
    let (_directory, path, mut state) = dirty_readonly_file()?;
    let before = state.clone();
    assert!(matches!(
        state.prepare_save(),
        Err(HostError::Editing(EditingError::ReadOnly))
    ));
    assert_state_unchanged(&state, &before);
    assert_eq!(fs::read_to_string(path)?, INITIAL);
    Ok(())
}
