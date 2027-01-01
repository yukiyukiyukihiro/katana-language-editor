use super::{
    CHANGED, INITIAL, PreparedBatch, SessionCandidate, TestResult, assert_state_unchanged,
    dirty_file_state, save_batch,
};
use crate::{
    event_batch::EventBatch,
    host::State,
    search_navigation::delivery::{ProjectionDelivery, Receipt},
    workspace_owner::document_search::DocumentSearchSession,
};
use katana_ui_core::{
    molecule::command_chrome::CommandChromeSearchEvent,
    molecule::structured::SearchControlStripEvent,
    text_surface::{
        TextSurfaceEvent, TextSurfaceScrollRequestRejection, TextSurfaceScrollRequestToken,
    },
};
use std::{fs, rc::Rc};

#[test]
fn workspace_prepared_drop_preserves_live_state_session_and_navigation_journal() -> TestResult {
    let (_directory, path, mut state) = dirty_file_state()?;
    let (old_projection, token) = queue_rejection(&mut state)?;
    let before = state.clone();
    let original_session = DocumentSearchSession::default();
    let mut session = original_session.clone();
    let original_receipts = receipts(&state);
    assert_eq!(original_receipts.len(), 1);

    prepare_and_drop(&state, &mut session)?;
    assert_state_unchanged(&state, &before);
    assert_eq!(state.search, before.search);
    assert_eq!(session, original_session);
    assert_eq!(fs::read_to_string(path)?, INITIAL);
    let after_drop_receipts = receipts(&state);
    assert_eq!(after_drop_receipts.len(), 1);
    assert!(Rc::ptr_eq(&original_receipts[0], &after_drop_receipts[0]));

    reject(&old_projection, &token);
    let after_old_delivery = receipts(&state);
    assert_eq!(after_old_delivery.len(), 2);
    assert!(Rc::ptr_eq(&original_receipts[0], &after_old_delivery[0]));
    Ok(())
}

fn queue_rejection(
    state: &mut State,
) -> TestResult<(ProjectionDelivery, TextSurfaceScrollRequestToken)> {
    let revision = state.snapshot().revision();
    state
        .search_navigation
        .activate_gutter(0, revision, state.latest_projection_revision)?;
    let token = state
        .search_navigation
        .pending()
        .ok_or("gutter request missing")?
        .token;
    let projection = state.search_navigation.delivery_view();
    reject(&projection, &token);
    Ok((projection, token))
}

fn reject(projection: &ProjectionDelivery, token: &TextSurfaceScrollRequestToken) {
    projection
        .capture(&[TextSurfaceEvent::ScrollRequestRejected {
            token: token.clone(),
            reason: TextSurfaceScrollRequestRejection::LogicalRowNotFound,
        }])
        .reject();
}

fn prepare_and_drop(state: &State, session: &mut DocumentSearchSession) -> TestResult {
    let prepared = PreparedBatch::prepare(
        state,
        query_batch(),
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
    drop(prepared);
    Ok(())
}

fn query_batch() -> EventBatch {
    let mut batch = save_batch();
    batch.search = vec![CommandChromeSearchEvent::Strip {
        event: SearchControlStripEvent::SearchQueryChanged(CHANGED.into()),
    }];
    batch
}

fn receipts(state: &crate::host::State) -> Vec<Rc<Receipt>> {
    let mut navigation = state.search_navigation.clone();
    let binding = navigation.current_binding();
    navigation.plan_recovery(binding)
}
