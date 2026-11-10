use crate::host::HostError;
use crate::{host::FunctionalEditorHost, search_events::SearchEventHandler};
use katana_language_editor::editing::{ByteSelection, DocumentSnapshot, EditTransaction};
use katana_language_editor::search::SearchError;
use katana_ui_core::molecule::{
    command_chrome::CommandChromeSearchEvent,
    structured::{SearchControlStripEvent as Strip, SearchNavigationDirection as Direction},
};

#[test]
fn query_change_resets_active_match_without_mutating_document_or_history() -> Result<(), String> {
    let host = FunctionalEditorHost::with_document("語 語 語", false)
        .map_err(|error| error.to_string())?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    state
        .move_selection(ByteSelection::new(8, 11))
        .map_err(|error| error.to_string())?;
    let original = state.snapshot().clone();
    let undo_len = state.history.undo_len();
    let redo_len = state.history.redo_len();

    query(&mut state, "語")?;

    assert_eq!(state.active_match, Some(0));
    assert_eq!(state.snapshot().selection(), original.selection());
    assert_eq!(state.snapshot().text(), original.text());
    assert_eq!(state.snapshot().revision(), original.revision());
    assert_eq!(state.history.undo_len(), undo_len);
    assert_eq!(state.history.redo_len(), redo_len);
    Ok(())
}

#[test]
fn next_uses_stored_active_match_after_selection_moves() -> Result<(), String> {
    let host = FunctionalEditorHost::with_document("語 語 語", false)
        .map_err(|error| error.to_string())?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    query(&mut state, "語")?;
    state
        .move_selection(ByteSelection::new(8, 11))
        .map_err(|error| error.to_string())?;

    navigate(&mut state, Direction::Next)?;

    assert_eq!(state.active_match, Some(1));
    assert_eq!(state.snapshot().selection().range(), 8..11);
    Ok(())
}

#[test]
fn document_refresh_resets_active_match_after_same_length_edit() -> Result<(), String> {
    let host = FunctionalEditorHost::with_document("語 語 語", false)
        .map_err(|error| error.to_string())?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    state.search_visible = true;
    query(&mut state, "語")?;
    state
        .move_selection(ByteSelection::new(8, 11))
        .map_err(|error| error.to_string())?;
    let transaction = EditTransaction::new(state.snapshot(), "文 語 語", ByteSelection::new(8, 11))
        .map_err(|error| error.to_string())?;

    state
        .apply_transaction(transaction)
        .map_err(|error| error.to_string())?;

    assert_eq!(state.active_match, Some(0));
    assert_eq!(state.snapshot().selection().range(), 8..11);
    Ok(())
}

#[test]
fn stale_results_navigation_fails_without_refreshing_or_changing_state() -> Result<(), String> {
    let mut state = searched_state("語 語", "語")?;
    advance_snapshot_revision(&mut state)?;
    let snapshot = state.snapshot().clone();
    let results = state.search_results.clone();
    let active = state.active_match;
    let selection = snapshot.selection();

    let result = SearchEventHandler::apply_events(
        &mut state,
        &[CommandChromeSearchEvent::Strip {
            event: Strip::SearchNavigationRequested {
                direction: Direction::Next,
            },
        }],
    );

    assert!(matches!(
        result,
        Err(HostError::Search(SearchError::StaleResults))
    ));
    assert_eq!(state.snapshot(), &snapshot);
    assert_eq!(state.snapshot().selection(), selection);
    assert_eq!(state.search_results, results);
    assert_eq!(state.active_match, active);
    Ok(())
}

fn searched_state(text: &str, value: &str) -> Result<crate::host::State, String> {
    let host =
        FunctionalEditorHost::with_document(text, false).map_err(|error| error.to_string())?;
    let shared = host.shared();
    let mut state = shared.borrow_mut().clone();
    query(&mut state, value)?;
    Ok(state)
}

fn advance_snapshot_revision(state: &mut crate::host::State) -> Result<(), String> {
    let current = state.snapshot().clone();
    state.snapshot = DocumentSnapshot::new(
        current.text(),
        current.selection(),
        current.revision() + 1,
        current.is_read_only(),
    )
    .map_err(|error| error.to_string())?;
    Ok(())
}

fn query(state: &mut crate::host::State, value: &str) -> Result<(), String> {
    SearchEventHandler::apply_events(
        state,
        &[CommandChromeSearchEvent::Strip {
            event: Strip::SearchQueryChanged(value.to_owned()),
        }],
    )
    .map_err(|error| error.to_string())
}

fn navigate(state: &mut crate::host::State, direction: Direction) -> Result<(), String> {
    SearchEventHandler::apply_events(
        state,
        &[CommandChromeSearchEvent::Strip {
            event: Strip::SearchNavigationRequested { direction },
        }],
    )
    .map_err(|error| error.to_string())
}
