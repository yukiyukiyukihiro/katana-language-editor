use super::SearchNavigationState;
use crate::{
    host::{FunctionalEditorHost, HostError},
    search_events::SearchEventHandler,
};
use katana_ui_core::{
    molecule::{
        command_chrome::CommandChromeSearchEvent,
        structured::{SearchControlStripEvent as Strip, SearchNavigationDirection},
    },
    text_surface::TextSurfaceScrollTarget,
};

#[test]
fn activate_tokens_are_monotonic_across_clear() -> Result<(), String> {
    let mut navigation = SearchNavigationState::default();
    navigation.activate(&(2..4)).map_err(|e| e.to_string())?;
    let first = navigation.pending().ok_or("first request missing")?;
    navigation.clear();
    navigation.activate(&(5..8)).map_err(|e| e.to_string())?;
    let second = navigation.pending().ok_or("second request missing")?;
    assert_ne!(first.token, second.token);
    assert_eq!(
        second.target,
        TextSurfaceScrollTarget::ByteRange {
            byte_start: 5,
            byte_end: 8
        }
    );
    Ok(())
}

#[test]
fn overflow_keeps_pending_request_unchanged() -> Result<(), String> {
    let mut navigation = SearchNavigationState::default();
    navigation.activate(&(0..1)).map_err(|e| e.to_string())?;
    let pending = navigation.pending();
    navigation.sequence = u64::MAX;
    assert!(matches!(
        navigation.activate(&(1..2)),
        Err(HostError::SearchNavigationOverflow)
    ));
    assert_eq!(navigation.pending(), pending);
    Ok(())
}

#[test]
fn navigation_preserves_document_snapshot_even_when_read_only() -> Result<(), String> {
    let host = FunctionalEditorHost::with_document("語 語", true).map_err(|e| e.to_string())?;
    let state = host.shared();
    let mut state = state.borrow_mut();
    state.search_visible = true;
    state.search.as_mut().ok_or("search state missing")?.query = "語".into();
    state.refresh_search().map_err(|e| e.to_string())?;
    let before = state.snapshot().clone();
    SearchEventHandler::apply_events(
        &mut state,
        &[CommandChromeSearchEvent::Strip {
            event: Strip::SearchNavigationRequested {
                direction: SearchNavigationDirection::Next,
            },
        }],
    )
    .map_err(|e| e.to_string())?;
    assert_eq!(state.snapshot(), &before);
    assert_eq!(state.active_match, Some(1));
    assert_readonly_navigation_state(&state)?;
    Ok(())
}

fn assert_readonly_navigation_state(state: &crate::host::State) -> Result<(), String> {
    assert_eq!(state.history.undo_len(), 0);
    assert_eq!(state.history.redo_len(), 0);
    assert!(!state.is_dirty());
    assert_eq!(
        state
            .search_navigation
            .pending()
            .ok_or("scroll request missing")?
            .target,
        TextSurfaceScrollTarget::ByteRange {
            byte_start: 4,
            byte_end: 7
        }
    );
    Ok(())
}

#[test]
fn close_clears_pending_and_keeps_sequence_monotonic() -> Result<(), String> {
    let host = FunctionalEditorHost::with_document("語 語", false).map_err(|e| e.to_string())?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    state.search_visible = true;
    state.search.as_mut().ok_or("search state missing")?.query = "語".into();
    state.refresh_search().map_err(|e| e.to_string())?;
    state
        .search_navigation
        .activate(&(0..3))
        .map_err(|e| e.to_string())?;
    let serial = state.search_navigation.sequence;
    SearchEventHandler::apply_events(&mut state, &[CommandChromeSearchEvent::CloseRequested])
        .map_err(|e| e.to_string())?;
    assert!(state.search_navigation.pending().is_none());
    state.search_visible = true;
    state
        .search_navigation
        .activate(&(0..3))
        .map_err(|e| e.to_string())?;
    assert!(state.search_navigation.sequence > serial);
    Ok(())
}

#[test]
fn query_and_document_refresh_clear_pending_request() -> Result<(), String> {
    let host = FunctionalEditorHost::with_document("語 語", false).map_err(|e| e.to_string())?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    state.search.as_mut().ok_or("search state missing")?.query = "語".into();
    state.refresh_search().map_err(|e| e.to_string())?;
    state
        .search_navigation
        .activate(&(0..3))
        .map_err(|e| e.to_string())?;
    SearchEventHandler::apply_events(
        &mut state,
        &[CommandChromeSearchEvent::Strip {
            event: Strip::SearchQueryChanged("語".into()),
        }],
    )
    .map_err(|e| e.to_string())?;
    assert!(state.search_navigation.pending().is_none());
    state
        .search_navigation
        .activate(&(0..3))
        .map_err(|e| e.to_string())?;
    state.refresh_search().map_err(|e| e.to_string())?;
    assert!(state.search_navigation.pending().is_none());
    Ok(())
}
