use crate::{
    host::{FunctionalEditorHost, HostError, State},
    search_events::SearchEventHandler,
};
use katana_ui_core::molecule::{
    command_chrome::CommandChromeSearchEvent,
    structured::{
        SearchControlStripEvent as Strip, SearchNavigationDirection as Direction, SearchOptionKind,
    },
};

#[test]
fn invalid_regex_disables_navigation_and_valid_query_restores_it() -> Result<(), String> {
    let mut state = new_state()?;
    enable_regex(&mut state)?;
    query(&mut state, "[")?;
    assert!(!capabilities(&state)?.navigation.is_available());
    query(&mut state, "語")?;
    assert!(capabilities(&state)?.navigation.is_available());
    Ok(())
}

#[test]
fn invalid_regex_navigation_events_are_noops_and_preserve_error() -> Result<(), String> {
    let mut state = new_state()?;
    let original = state.snapshot().clone();
    invalid_batch(&mut state)?;
    let error = validation_error(&state)?;
    navigate(&mut state, Direction::Previous)?;
    assert_eq!(state.snapshot(), &original);
    assert_eq!(state.snapshot().selection(), original.selection());
    assert_eq!(state.snapshot().revision(), original.revision());
    assert_eq!(state.history.undo_len(), 0);
    assert_eq!(state.history.redo_len(), 0);
    assert_eq!(validation_error(&state)?, error);
    let search = state.search.as_ref().ok_or("search state absent")?;
    assert_eq!(search.query, "[");
    assert!(search.regex);
    assert!(state.search_results.is_none());
    assert_eq!(state.active_match, None);
    Ok(())
}

#[test]
fn missing_results_without_validation_error_returns_typed_error() -> Result<(), String> {
    let mut state = new_state()?;
    let original = state.snapshot().clone();
    state.search_results = None;
    assert!(matches!(
        SearchEventHandler::apply_events(&mut state, &[navigation(Direction::Next)]),
        Err(HostError::MissingSearchResults)
    ));
    assert_eq!(state.snapshot(), &original);
    assert!(state.search_results.is_none());
    assert!(
        state
            .search
            .as_ref()
            .is_some_and(|search| search.validation_error.is_none())
    );
    assert_eq!(state.history.undo_len(), 0);
    assert_eq!(state.history.redo_len(), 0);
    Ok(())
}

fn new_state() -> Result<State, String> {
    let host =
        FunctionalEditorHost::with_document("語 語", false).map_err(|error| error.to_string())?;
    let shared = host.shared();
    let state = shared.borrow().clone();
    Ok(state)
}

fn invalid_batch(state: &mut State) -> Result<(), String> {
    SearchEventHandler::apply_events(
        state,
        &[
            CommandChromeSearchEvent::Strip {
                event: Strip::SearchQueryChanged("[".to_owned()),
            },
            CommandChromeSearchEvent::Strip {
                event: Strip::SearchOptionChanged {
                    option: SearchOptionKind::UseRegex,
                    enabled: true,
                },
            },
            navigation(Direction::Next),
            navigation(Direction::Previous),
        ],
    )
    .map_err(|error| error.to_string())
}

fn query(state: &mut State, value: &str) -> Result<(), String> {
    SearchEventHandler::apply_events(
        state,
        &[CommandChromeSearchEvent::Strip {
            event: Strip::SearchQueryChanged(value.to_owned()),
        }],
    )
    .map_err(|error| error.to_string())
}

fn enable_regex(state: &mut State) -> Result<(), String> {
    SearchEventHandler::apply_events(
        state,
        &[CommandChromeSearchEvent::Strip {
            event: Strip::SearchOptionChanged {
                option: SearchOptionKind::UseRegex,
                enabled: true,
            },
        }],
    )
    .map_err(|error| error.to_string())
}

fn navigate(state: &mut State, direction: Direction) -> Result<(), String> {
    SearchEventHandler::apply_events(state, &[navigation(direction)])
        .map_err(|error| error.to_string())
}

fn navigation(direction: Direction) -> CommandChromeSearchEvent {
    CommandChromeSearchEvent::Strip {
        event: Strip::SearchNavigationRequested { direction },
    }
}

fn capabilities(
    state: &State,
) -> Result<katana_ui_core::molecule::command_chrome::SearchControlCapabilities, String> {
    state
        .search
        .as_ref()
        .map(|search| {
            search
                .presentation(None, None, false, None)
                .value
                .capabilities
        })
        .ok_or_else(|| "search state absent".to_owned())
}

fn validation_error(state: &State) -> Result<String, String> {
    state
        .search
        .as_ref()
        .and_then(|search| search.validation_error.clone())
        .ok_or_else(|| "validation error absent".to_owned())
}
