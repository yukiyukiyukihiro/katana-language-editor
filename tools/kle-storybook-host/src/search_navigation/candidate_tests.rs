use super::*;
use katana_ui_core::text_surface::{
    TextSurfaceEvent, TextSurfaceScrollRequestAcknowledgement, TextSurfaceScrollRequestRejection,
    TextSurfaceScrollRequestResult, TextSurfaceScrollRequestToken,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn request(state: &SearchNavigationState) -> Result<TextSurfaceScrollRequest, &'static str> {
    state.pending().ok_or("missing request")
}

#[test]
fn process_tokens_do_not_reset_for_another_document_or_clone() -> TestResult {
    let mut first = SearchNavigationState::default();
    first.activate(&(0..1))?;
    let token = request(&first)?.token;
    let mut cloned = first.clone();
    cloned.activate(&(0..1))?;
    let mut other = SearchNavigationState::default();
    other.activate(&(0..1))?;
    assert_ne!(token, request(&cloned)?.token);
    assert_ne!(token, request(&other)?.token);
    assert_ne!(request(&cloned)?.token, request(&other)?.token);
    Ok(())
}

#[test]
fn search_clear_preserves_gutter_and_its_original_issuance() -> TestResult {
    let mut state = SearchNavigationState::default();
    state.activate_gutter(usize::MAX, 7, 10)?;
    let before = request(&state)?;
    state.clear();
    assert_eq!(state.pending_for(7, 11), Some(before.clone()));
    assert_eq!(
        state.issued,
        Some(Issuance {
            edit_revision: 7,
            projection_revision: 10,
            binding: ScrollBinding::Standalone,
        })
    );
    assert_eq!(
        before.target,
        TextSurfaceScrollTarget::LogicalRow {
            logical_row: usize::MAX
        }
    );
    assert_eq!(before.alignment, TextSurfaceScrollAlignment::Center);
    assert_eq!(state.pending_for(8, 11), None);
    assert_eq!(state.pending_for(7, 9), None);
    Ok(())
}

#[test]
fn same_row_activations_issue_new_tokens_while_reprojection_preserves_pending() -> TestResult {
    let mut state = SearchNavigationState::default();
    state.activate_gutter(4, 7, 10)?;
    let before = request(&state)?;
    assert_eq!(state.pending_for(7, 11), Some(before.clone()));
    assert_eq!(state.pending(), Some(before.clone()));
    state.activate_gutter(4, 7, 11)?;
    assert_ne!(request(&state)?.token, before.token);
    let activated = request(&state)?;
    state.activate_at(&(0..1), 7, 12)?;
    let search_intent = request(&state)?;
    state.activate_gutter(4, 7, 13)?;
    assert_ne!(request(&state)?.token, activated.token);
    assert_ne!(request(&state)?.token, search_intent.token);
    Ok(())
}

#[test]
fn old_rejection_cannot_clear_a_later_same_row_activation() -> TestResult {
    let mut state = SearchNavigationState::default();
    state.activate_gutter(2, 7, 10)?;
    let token = request(&state)?.token;
    let event = TextSurfaceEvent::ScrollRequestRejected {
        token: token.clone(),
        reason: TextSurfaceScrollRequestRejection::LogicalRowNotFound,
    };
    state.settle(&event);
    assert_eq!(state.pending(), None);
    let terminal = state.terminal.clone();
    state.activate_gutter(2, 7, 11)?;
    let retried = request(&state)?;
    assert_ne!(retried.token, token);
    state.activate_gutter(2, 7, 11)?;
    let latest = request(&state)?;
    assert_ne!(latest.token, retried.token);
    state.settle(&event);
    state.settle(&ack(TextSurfaceScrollRequestToken::new("unknown")));
    assert_eq!(state.pending(), Some(latest));
    assert_eq!(state.terminal, None);
    assert!(matches!(
        terminal,
        Some(TextSurfaceScrollRequestResult::Rejected { .. })
    ));
    Ok(())
}

#[test]
fn matching_ack_does_not_require_delivery_projection_to_equal_issued_projection() -> TestResult {
    let mut state = SearchNavigationState::default();
    state.activate_gutter(2, 7, 10)?;
    let token = request(&state)?.token;
    assert_eq!(state.pending_for(7, 11), state.pending());
    state.settle(&ack(token.clone()));
    assert_eq!(state.pending(), None);
    assert!(matches!(
        state.terminal,
        Some(TextSurfaceScrollRequestResult::Acknowledged(_))
    ));
    state.settle(&ack(token));
    assert_eq!(state.pending(), None);
    Ok(())
}

#[test]
fn content_change_invalidates_pending_and_allows_same_row_reactivation() -> TestResult {
    let mut state = SearchNavigationState::default();
    state.observe_content(7);
    state.activate_gutter(2, 7, 10)?;
    let before = state.pending();
    state.observe_content(7);
    state.clear();
    assert_eq!(state.pending(), before);
    state.observe_content(8);
    assert_eq!(state.pending(), None);
    state.activate_gutter(2, 8, 11)?;
    assert_ne!(
        request(&state)?.token,
        before.ok_or("missing request")?.token
    );
    Ok(())
}

#[test]
fn overflow_keeps_gutter_metadata_and_request_unchanged() -> TestResult {
    let mut state = SearchNavigationState::default();
    state.activate_gutter(2, 7, 10)?;
    let before = state.pending();
    let issued = state.issued.clone();
    state.sequence = u64::MAX;
    assert!(matches!(
        state.activate_gutter(3, 7, 11),
        Err(HostError::SearchNavigationOverflow)
    ));
    assert_eq!(state.pending(), before);
    assert_eq!(state.issued, issued);
    Ok(())
}

fn ack(token: TextSurfaceScrollRequestToken) -> TextSurfaceEvent {
    const ACK_SCROLL_Y: i32 = 42;
    TextSurfaceEvent::ScrollRequestAcknowledged(TextSurfaceScrollRequestAcknowledgement {
        token,
        target_bounds: None,
        scroll_x: 0,
        scroll_y: ACK_SCROLL_Y,
    })
}
