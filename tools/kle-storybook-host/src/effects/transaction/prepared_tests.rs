use super::{PreparedBatch, SessionCandidate};
use crate::{
    FunctionalEditorHost,
    event_batch::EventBatch,
    host::{HostError, State},
};
use katana_language_editor::editing::{ByteSelection, EditTransaction};
use katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent;
use std::{error::Error, fs, path::PathBuf};

#[path = "prepared_tests/global.rs"]
mod global;
#[path = "prepared_tests/notification_idle.rs"]
mod notification_idle;
#[path = "prepared_tests/origin.rs"]
mod origin;
#[path = "prepared_tests/session_mismatch.rs"]
mod session_mismatch;
#[path = "prepared_tests/workspace.rs"]
mod workspace;

const INITIAL: &str = "initial";
const CHANGED: &str = "changed";
type TestResult<T = ()> = Result<T, Box<dyn Error>>;

#[test]
fn file_backed_prepared_save_drop_keeps_live_state_and_disk() -> TestResult {
    let (_directory, path, state) = dirty_file_state()?;
    let before = state.clone();
    let prepared = PreparedBatch::prepare(
        &state,
        save_batch(),
        None,
        None,
        SessionCandidate::Standalone,
    )?;
    drop(prepared);
    assert_state_unchanged(&state, &before);
    assert_eq!(fs::read_to_string(path)?, INITIAL);
    Ok(())
}

#[test]
fn file_backed_prepared_save_commits_after_external_io_succeeds() -> TestResult {
    let (_directory, path, mut state) = dirty_file_state()?;
    PreparedBatch::prepare(
        &state,
        save_batch(),
        None,
        None,
        SessionCandidate::Standalone,
    )?
    .commit(&mut state, super::SessionOwner::Standalone)?;
    assert_eq!(fs::read_to_string(path)?, CHANGED);
    assert!(!state.is_dirty());
    assert!(!state.storage.has_pending_save());
    Ok(())
}

#[test]
fn file_backed_prepared_save_io_failure_does_not_commit_live_state() -> TestResult {
    let (directory, path, mut state) = dirty_file_state()?;
    let before = state.clone();
    let prepared = PreparedBatch::prepare(
        &state,
        save_batch(),
        None,
        None,
        SessionCandidate::Standalone,
    )?;
    let backup = directory.path().join("backup.md");
    fs::rename(&path, &backup)?;
    fs::create_dir(&path)?;
    assert!(matches!(
        prepared.commit(&mut state, super::SessionOwner::Standalone),
        Err(HostError::Storage(crate::StorageError::Io { .. }))
    ));
    assert_state_unchanged(&state, &before);
    assert_eq!(fs::read_to_string(backup)?, INITIAL);
    Ok(())
}

fn dirty_file_state() -> TestResult<(tempfile::TempDir, PathBuf, State)> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    fs::write(&path, INITIAL)?;
    let host = FunctionalEditorHost::with_file(&path, false)?;
    let mut state = host.shared().borrow().clone();
    let transaction = EditTransaction::new(
        state.snapshot(),
        CHANGED,
        ByteSelection::new(CHANGED.len(), CHANGED.len()),
    )?;
    state.apply_transaction(transaction)?;
    Ok((directory, path, state))
}

fn save_batch() -> EventBatch {
    EventBatch {
        text: Vec::new(),
        toolbar: vec![CommandChromeToolbarEvent::CommandActivated {
            action_id: "save".into(),
        }],
        search: Vec::new(),
    }
}

fn assert_state_unchanged(actual: &State, expected: &State) {
    assert_eq!(actual.snapshot(), expected.snapshot());
    assert_eq!(actual.history.undo_len(), expected.history.undo_len());
    assert_eq!(actual.history.redo_len(), expected.history.redo_len());
    assert_eq!(actual.saved_revision, expected.saved_revision);
    assert_eq!(actual.pending_save_revision, expected.pending_save_revision);
    assert_eq!(actual.storage.text(), expected.storage.text());
    assert_eq!(
        actual.storage.has_pending_save(),
        expected.storage.has_pending_save()
    );
    assert_eq!(
        actual.search_navigation.pending(),
        expected.search_navigation.pending()
    );
}
