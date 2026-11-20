#![cfg(test)]

use super::super::super::{CHANGED, INITIAL, PreparedBatch, SessionCandidate};
use super::super::{TestResult, assert_state_unchanged, idle_observation_for};
use super::prepare_idle;
use crate::{
    FunctionalEditorHost, host::State, search_navigation::delivery::Receipt,
    workspace_owner::document_search::DocumentSearchSession,
};
use katana_language_editor::editing::{ByteSelection, EditTransaction};
use katana_ui_core::text_surface::{TextSurfaceEvent, TextSurfaceScrollRequestRejection};
use std::{fs, path::PathBuf, rc::Rc};

const DIRTY_EDIT_HISTORY_ENTRIES: usize = 1;
const SEEDED_JOURNAL_RECEIPTS: usize = 1;
const SESSION_QUERY: &str = "changed";

pub(super) fn pending_file_host() -> TestResult<(tempfile::TempDir, PathBuf, FunctionalEditorHost)>
{
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    fs::write(&path, INITIAL)?;
    let host = FunctionalEditorHost::with_file(&path, false)?;
    {
        let shared = host.shared();
        let mut state = shared.borrow_mut();
        let edit = EditTransaction::new(
            state.snapshot(),
            CHANGED,
            ByteSelection::new(CHANGED.len(), CHANGED.len()),
        )?;
        state.apply_transaction(edit)?;
        state.prepare_save()?;
        state.search.as_mut().ok_or("search state missing")?.query = SESSION_QUERY.into();
        state.refresh_search()?;
    }
    assert_eq!(fs::read(&path)?, INITIAL.as_bytes());
    Ok((directory, path, host))
}

pub(super) type PendingIdle = (
    State,
    DocumentSearchSession,
    PreparedBatch,
    Vec<Rc<Receipt>>,
);

pub(super) fn prepare_pending_idle(host: &FunctionalEditorHost) -> TestResult<PendingIdle> {
    let observation = idle_observation_for(host)?;
    assert!(matches!(observation.idle_snapshots()?, (None, None)));
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    seed_journal(&mut state)?;
    assert!(state.storage.has_pending_save());
    assert_eq!(
        state.pending_save_revision,
        Some(state.snapshot().revision())
    );
    assert_eq!(state.history.undo_len(), DIRTY_EDIT_HISTORY_ENTRIES);
    let before = state.clone();
    let mut session = DocumentSearchSession::default();
    session.capture(&state);
    assert_ne!(session, DocumentSearchSession::default());
    let journal = receipts(&state);
    assert_eq!(journal.len(), SEEDED_JOURNAL_RECEIPTS);
    let prepared = prepare_idle(
        &state,
        observation,
        SessionCandidate::workspace(session.clone()),
    )?;
    assert!(prepared.next.storage.has_pending_save());
    assert_eq!(prepared.recovery.len(), SEEDED_JOURNAL_RECEIPTS);
    assert!(prepared.next.search_navigation.pending().is_none());
    assert_complete_state_unchanged(&state, &before)?;
    assert_journal_preserved(&state, &journal);
    Ok((before, session, prepared, journal))
}

fn seed_journal(state: &mut State) -> TestResult {
    let revision = state.snapshot().revision();
    let projection = state.latest_projection_revision;
    state
        .search_navigation
        .activate_gutter(0, revision, projection)?;
    let token = state
        .search_navigation
        .pending()
        .ok_or("gutter request missing")?
        .token;
    state
        .search_navigation
        .delivery_view()
        .capture(&[TextSurfaceEvent::ScrollRequestRejected {
            token,
            reason: TextSurfaceScrollRequestRejection::LogicalRowNotFound,
        }])
        .reject();
    Ok(())
}

fn receipts(state: &State) -> Vec<Rc<Receipt>> {
    let mut navigation = state.search_navigation.clone();
    let binding = navigation.current_binding();
    navigation.plan_recovery(binding)
}

fn assert_journal_preserved(state: &State, expected: &[Rc<Receipt>]) {
    let actual = receipts(state);
    assert_eq!(actual.len(), SEEDED_JOURNAL_RECEIPTS);
    assert_eq!(actual.len(), expected.len());
    for (actual, expected) in actual.iter().zip(expected) {
        assert!(Rc::ptr_eq(actual, expected));
        assert_eq!(actual, expected);
    }
}

pub(super) fn assert_failed_commit(
    host: &FunctionalEditorHost,
    before: &State,
    session: &DocumentSearchSession,
    original_session: &DocumentSearchSession,
    journal: &[Rc<Receipt>],
) -> TestResult {
    let shared = host.shared();
    let state = shared.borrow();
    assert_complete_state_unchanged(&state, before)?;
    assert_eq!(session, original_session);
    let after = receipts(&state);
    assert_eq!(after.len(), journal.len());
    assert!(!journal.is_empty());
    for (actual, expected) in after.iter().zip(journal) {
        assert!(Rc::ptr_eq(actual, expected));
        assert_eq!(actual, expected);
    }
    assert!(state.storage.has_pending_save());
    Ok(())
}

pub(super) fn assert_complete_state_unchanged(actual: &State, expected: &State) -> TestResult {
    assert_state_unchanged(actual, expected);
    assert_eq!(actual.search, expected.search);
    assert_eq!(actual.search_visible, expected.search_visible);
    assert_eq!(actual.active_match, expected.active_match);
    assert_eq!(
        actual.latest_projection_revision,
        expected.latest_projection_revision
    );
    assert_eq!(
        actual.storage.document_path(),
        expected.storage.document_path()
    );
    assert_eq!(
        actual.pending_history_restore,
        expected.pending_history_restore
    );
    assert!(actual.history_input_document.is_none() && expected.history_input_document.is_none());
    assert_eq!(actual.is_dirty(), expected.is_dirty());
    assert_history_entries_unchanged(actual, expected)
}

fn assert_history_entries_unchanged(actual: &State, expected: &State) -> TestResult {
    let mut actual_history = actual.history.clone();
    let mut expected_history = expected.history.clone();
    let mut actual_snapshot = actual.snapshot.clone();
    let mut expected_snapshot = expected.snapshot.clone();
    let count = expected.history.undo_len();
    for redo in [false, true] {
        for _ in 0..count {
            let (next_actual, actual_ui) = actual_history.move_history(&actual_snapshot, redo)?;
            let (next_expected, expected_ui) =
                expected_history.move_history(&expected_snapshot, redo)?;
            assert_eq!(next_actual, next_expected);
            assert_eq!(actual_ui, expected_ui);
            actual_snapshot = next_actual;
            expected_snapshot = next_expected;
        }
    }
    Ok(())
}

pub(super) fn assert_directory_entries(path: &std::path::Path, expected: &[&str]) -> TestResult {
    let mut actual = fs::read_dir(path)?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect::<Result<Vec<_>, _>>()?;
    actual.sort();
    let expected = expected
        .iter()
        .map(|name| std::ffi::OsString::from(*name))
        .collect::<Vec<_>>();
    assert_eq!(actual, expected);
    Ok(())
}
