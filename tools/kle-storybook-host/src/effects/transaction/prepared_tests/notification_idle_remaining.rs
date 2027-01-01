#![cfg(test)]

use super::super::{INITIAL, PreparedBatch, SessionCandidate};
use super::{TestResult, batch, idle_observation_for, notification_idle_options, retained_root};
use crate::{
    FunctionalEditorHost, HistoryObservation, HostError, effects::transaction::SessionOwner,
    host::State,
};
use katana_ui_core::text_surface::TextSurfaceEvent;
use std::fs;
use uuid::Uuid;

#[path = "notification_idle_rollback.rs"]
mod rollback;

use rollback::{
    assert_complete_state_unchanged, assert_directory_entries, assert_failed_commit,
    pending_file_host, prepare_pending_idle,
};

const EXTERNAL_TEXT: &str = "external owner changed this file";

#[test]
fn readonly_notification_idle_commits_genuine_empty_frame_without_mutation() -> TestResult {
    let host = FunctionalEditorHost::with_document(INITIAL, true)?;
    let observation = idle_observation_for(&host)?;
    assert!(matches!(observation.idle_snapshots()?, (None, None)));
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    let before = state.clone();
    assert!(state.snapshot().is_read_only());
    let prepared = prepare_idle(&state, observation, SessionCandidate::Standalone)?;
    assert_complete_state_unchanged(&state, &before)?;
    prepared.commit(&mut state, SessionOwner::Standalone)?;
    assert_complete_state_unchanged(&state, &before)
}

#[test]
fn readonly_notification_idle_keeps_malformed_phase_rejection() -> TestResult {
    let host = FunctionalEditorHost::with_document(INITIAL, true)?;
    let valid = idle_observation_for(&host)?;
    assert!(matches!(valid.idle_snapshots()?, (None, None)));
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    prepare_idle(&state, valid, SessionCandidate::Standalone)?
        .commit(&mut state, SessionOwner::Standalone)?;
    drop(state);
    let malformed = malformed_for(&host)?;
    let state = shared.borrow();
    let before = state.clone();
    assert!(state.snapshot().is_read_only());
    let result = prepare_idle(&state, malformed, SessionCandidate::Standalone);
    assert!(matches!(result, Err(HostError::InvalidHistoryObservation)));
    assert_complete_state_unchanged(&state, &before)
}

#[test]
fn notification_idle_pending_save_directory_failure_preserves_live_state() -> TestResult {
    let (directory, path, host) = pending_file_host()?;
    let (before, mut session, prepared, journal) = prepare_pending_idle(&host)?;
    let original_session = session.clone();
    assert_eq!(fs::read(&path)?, INITIAL.as_bytes());
    let backup = directory.path().join("original.md");
    fs::rename(&path, &backup)?;
    fs::create_dir(&path)?;
    assert!(matches!(
        prepared.commit(
            &mut host.shared().borrow_mut(),
            SessionOwner::workspace(&mut session)
        ),
        Err(HostError::Storage(crate::StorageError::Io { .. }))
    ));
    assert_failed_commit(&host, &before, &session, &original_session, &journal)?;
    assert_eq!(fs::read(&backup)?, INITIAL.as_bytes());
    assert!(path.is_dir());
    assert_eq!(fs::read_dir(&path)?.count(), 0);
    assert_directory_entries(directory.path(), &["document.md", "original.md"])
}

#[test]
fn notification_idle_pending_save_external_change_preserves_live_state() -> TestResult {
    let (directory, path, host) = pending_file_host()?;
    let (before, mut session, prepared, journal) = prepare_pending_idle(&host)?;
    let original_session = session.clone();
    assert_eq!(fs::read(&path)?, INITIAL.as_bytes());
    fs::write(&path, EXTERNAL_TEXT)?;
    assert!(matches!(
        prepared.commit(
            &mut host.shared().borrow_mut(),
            SessionOwner::workspace(&mut session)
        ),
        Err(HostError::Storage(
            crate::StorageError::ExternalChange { .. }
        ))
    ));
    assert_failed_commit(&host, &before, &session, &original_session, &journal)?;
    assert_eq!(fs::read(&path)?, EXTERNAL_TEXT.as_bytes());
    assert_directory_entries(directory.path(), &["document.md"])
}

fn prepare_idle(
    state: &State,
    observation: HistoryObservation,
    session: SessionCandidate,
) -> Result<PreparedBatch, HostError> {
    PreparedBatch::prepare_observed(
        state,
        batch(vec![TextSurfaceEvent::FocusChanged(true)]),
        None,
        session,
        notification_idle_options(observation),
    )
}

fn malformed_for(host: &FunctionalEditorHost) -> TestResult<HistoryObservation> {
    let root = retained_root(host)?;
    let before = root.ui_selection_before_input();
    Ok(HistoryObservation::new(
        1.0,
        host.history_binding(Uuid::new_v4()),
        before.clone(),
        before,
    ))
}
