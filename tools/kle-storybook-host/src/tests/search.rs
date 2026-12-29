use crate::{host::FunctionalEditorHost, search_events::SearchEventHandler};
use katana_language_editor::editing::ByteSelection;
use katana_ui_core::molecule::{
    command_chrome::CommandChromeSearchEvent,
    structured::{
        SearchControlStripEvent as Strip, SearchNavigationDirection as Direction, SearchOptionKind,
        SearchReplaceScope,
    },
};

mod accelerator;
mod focus;
mod rejection;
mod replacement;
mod sequence;

#[test]
fn initial_empty_query_has_an_explicit_zero_result_count() -> Result<(), String> {
    let host = FunctionalEditorHost::with_document("日本語⭐️", false)
        .map_err(|error| error.to_string())?;
    let shared = host.shared();
    let state = shared.borrow();
    let results = state
        .search_results
        .as_ref()
        .ok_or("initial results absent")?;
    assert!(results.matches().is_empty());
    let search = state.search.as_ref().ok_or("initial search absent")?;
    let presentation = search.presentation(Some(results.matches().len()), None, false, None);
    assert_eq!(presentation.value.result_count, Some(0));
    assert!(
        !presentation
            .value
            .strings
            .result_summary
            .zero_results
            .is_empty()
    );
    Ok(())
}

#[test]
fn invalid_regex_is_retained_and_a_valid_query_recovers() -> Result<(), String> {
    let host =
        FunctionalEditorHost::with_document("語 語", false).map_err(|error| error.to_string())?;
    let state = host.shared();
    let mut state = state.borrow_mut();
    set_regex(&mut state, true)?;
    query(&mut state, "[")?;
    assert_invalid_search_state(&state)?;
    query(&mut state, "語")?;
    assert!(
        state
            .search
            .as_ref()
            .ok_or("search absent")?
            .validation_error
            .is_none()
    );
    assert_eq!(
        state
            .search_results
            .as_ref()
            .map(|results| results.matches().len()),
        Some(2)
    );
    Ok(())
}

fn assert_invalid_search_state(state: &crate::host::State) -> Result<(), String> {
    let search = state.search.as_ref().ok_or("search absent")?;
    assert_eq!(search.query, "[");
    let validation_error = search
        .validation_error
        .as_ref()
        .ok_or("validation error absent")?;
    let presentation = search.presentation(None, None, false, None);
    assert_eq!(presentation.value.result_count, None);
    assert_eq!(
        presentation.value.strings.result_summary.empty,
        *validation_error
    );
    assert!(!presentation.value.capabilities.replace.is_available());
    assert!(state.search_results.is_none());
    assert_eq!(state.history.undo_len(), 0);
    Ok(())
}

#[test]
fn search_navigation_cycles_through_three_matches() -> Result<(), String> {
    let host = FunctionalEditorHost::with_document("語 語 語", false)
        .map_err(|error| error.to_string())?;
    let state = host.shared();
    let mut state = state.borrow_mut();
    state
        .move_selection(ByteSelection::new(11, 4))
        .map_err(|error| error.to_string())?;
    let before = state.snapshot().clone();
    query(&mut state, "語")?;
    navigate(&mut state, Direction::Next)?;
    assert_eq!(state.active_match, Some(1));
    navigate(&mut state, Direction::Next)?;
    assert_eq!(state.active_match, Some(2));
    navigate(&mut state, Direction::Next)?;
    assert_eq!(state.active_match, Some(0));
    navigate(&mut state, Direction::Previous)?;
    assert_eq!(state.active_match, Some(2));
    assert_eq!(state.snapshot(), &before);
    Ok(())
}

#[test]
fn search_options_are_applied_to_core_queries() -> Result<(), String> {
    let host =
        FunctionalEditorHost::with_document("語 語", false).map_err(|error| error.to_string())?;
    let state = host.shared();
    let mut state = state.borrow_mut();
    apply(
        &mut state,
        Strip::SearchOptionChanged {
            option: SearchOptionKind::MatchCase,
            enabled: true,
        },
    )?;
    assert!(state.search.as_ref().ok_or("search absent")?.case_sensitive);
    Ok(())
}

fn query(state: &mut crate::host::State, value: &str) -> Result<(), String> {
    apply(state, Strip::SearchQueryChanged(value.to_owned()))
}

fn navigate(state: &mut crate::host::State, direction: Direction) -> Result<(), String> {
    apply(state, Strip::SearchNavigationRequested { direction })
}

fn replace(
    state: &mut crate::host::State,
    scope: SearchReplaceScope,
    value: &str,
) -> Result<(), String> {
    apply(
        state,
        Strip::ReplaceRequested {
            scope,
            value: value.to_owned(),
        },
    )
}

fn set_regex(state: &mut crate::host::State, enabled: bool) -> Result<(), String> {
    apply(
        state,
        Strip::SearchOptionChanged {
            option: SearchOptionKind::UseRegex,
            enabled,
        },
    )
}

fn apply(state: &mut crate::host::State, event: Strip) -> Result<(), String> {
    SearchEventHandler::apply_events(state, &[CommandChromeSearchEvent::Strip { event }])
        .map_err(|error| error.to_string())
}
