use super::{
    CHANGED, INITIAL, PreparedBatch, SessionCandidate, TestResult, assert_state_unchanged,
    dirty_file_state, save_batch,
};
use crate::{
    HostError,
    search_navigation::{ScrollBinding, delivery::Receipt},
    workspace_owner::document_search::DocumentSearchSession,
};
use katana_ui_core::{
    molecule::{command_chrome::CommandChromeSearchEvent, structured::SearchControlStripEvent},
    text_surface::{TextSurfaceEvent, TextSurfaceScrollRequestRejection},
};
use std::{fs, rc::Rc};

#[test]
fn workspace_owner_rejects_standalone_candidate_before_real_file_write() -> TestResult {
    let (_directory, path, mut state) = dirty_file_state()?;
    let receipts = add_journal_receipt(&mut state)?;
    let before = state.clone();
    let mut session = DocumentSearchSession::default();
    let session_before_commit = session.clone();
    let prepared = PreparedBatch::prepare(
        &state,
        save_batch(),
        None,
        None,
        SessionCandidate::Standalone,
    )?;

    assert_session_mismatch(prepared.commit(
        &mut state,
        super::super::SessionOwner::workspace(&mut session),
    ));
    assert_state_unchanged(&state, &before);
    assert_eq!(session, session_before_commit);
    assert_receipts_unchanged(&state, &receipts);
    assert_eq!(fs::read_to_string(path)?, INITIAL);
    Ok(())
}

#[test]
fn standalone_owner_rejects_workspace_candidate_before_real_file_write() -> TestResult {
    let (_directory, path, mut state) = dirty_file_state()?;
    let receipts = add_journal_receipt(&mut state)?;
    let before = state.clone();
    let session = DocumentSearchSession::default();
    let prepared = PreparedBatch::prepare(
        &state,
        save_batch(),
        None,
        None,
        SessionCandidate::workspace(session),
    )?;

    assert_session_mismatch(prepared.commit(&mut state, super::super::SessionOwner::Standalone));
    assert_state_unchanged(&state, &before);
    assert_receipts_unchanged(&state, &receipts);
    assert_eq!(fs::read_to_string(path)?, INITIAL);
    Ok(())
}

#[test]
fn changed_workspace_session_rejects_query_and_save_before_real_file_write() -> TestResult {
    let (_directory, path, mut state) = dirty_file_state()?;
    let receipts = add_journal_receipt(&mut state)?;
    let before = state.clone();
    let original_session = DocumentSearchSession::default();
    let mut session = original_session.clone();
    let prepared = prepare_query_candidate(&state, &session)?;
    session.capture(&prepared.next);
    assert_ne!(session, original_session);
    let session_before_commit = session.clone();

    assert_session_mismatch(prepared.commit(
        &mut state,
        super::super::SessionOwner::workspace(&mut session),
    ));
    assert_state_unchanged(&state, &before);
    assert_eq!(session, session_before_commit);
    assert_receipts_unchanged(&state, &receipts);
    assert_eq!(fs::read_to_string(path)?, INITIAL);
    Ok(())
}

fn query_and_save_batch() -> crate::event_batch::EventBatch {
    let mut batch = save_batch();
    batch.search = vec![CommandChromeSearchEvent::Strip {
        event: SearchControlStripEvent::SearchQueryChanged(CHANGED.into()),
    }];
    batch
}

fn prepare_query_candidate(
    state: &crate::host::State,
    session: &DocumentSearchSession,
) -> TestResult<PreparedBatch> {
    let prepared = PreparedBatch::prepare(
        state,
        query_and_save_batch(),
        None,
        None,
        SessionCandidate::workspace(session.clone()),
    )?;
    assert_eq!(
        prepared
            .next
            .search
            .as_ref()
            .map(|search| search.query.as_str()),
        Some(CHANGED)
    );
    assert!(prepared.next.storage.has_pending_save());
    Ok(prepared)
}

fn add_journal_receipt(state: &mut crate::host::State) -> TestResult<Vec<Rc<Receipt>>> {
    let revision = state.snapshot().revision();
    state
        .search_navigation
        .activate_gutter(0, revision, state.latest_projection_revision)?;
    let token = state
        .search_navigation
        .pending()
        .ok_or("navigation request missing")?
        .token;
    state
        .search_navigation
        .delivery_view()
        .capture(&[TextSurfaceEvent::ScrollRequestRejected {
            token,
            reason: TextSurfaceScrollRequestRejection::LogicalRowNotFound,
        }])
        .reject();
    let receipts = receipts(state);
    assert!(!receipts.is_empty());
    Ok(receipts)
}

fn assert_session_mismatch(result: Result<(), HostError>) {
    assert!(matches!(result, Err(HostError::SearchSessionMismatch)));
}

fn assert_receipts_unchanged(state: &crate::host::State, before: &[Rc<Receipt>]) {
    let after = receipts(state);
    assert_eq!(after.len(), before.len());
    assert!(
        before
            .iter()
            .zip(after.iter())
            .all(|(before, after)| Rc::ptr_eq(before, after))
    );
}

fn receipts(state: &crate::host::State) -> Vec<Rc<Receipt>> {
    let mut navigation = state.search_navigation.clone();
    navigation.plan_recovery(ScrollBinding::Standalone)
}
