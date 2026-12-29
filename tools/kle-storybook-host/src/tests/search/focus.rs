use crate::host::{FunctionalEditorHost, State};
use crate::search_events::SearchEventHandler;
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceSearchPresentation;
use katana_ui_core::molecule::command_chrome::{
    CommandChromeSearchEvent, SearchNavigationFocusScope,
};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn search_presentation_uses_canonical_scope_and_one_shot_focus_request() -> TestResult {
    let host = FunctionalEditorHost::with_document("needle", false)?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    let first = open(&mut state)?;
    assert_first_focus_request(&state, &first)?;

    let repeated_open = open(&mut state)?;
    assert_ne!(repeated_open.query_focus_request, first.query_focus_request);
    SearchEventHandler::apply_events(&mut state, &[CommandChromeSearchEvent::CloseRequested])?;
    let reopened = open(&mut state)?;
    assert_ne!(
        reopened.query_focus_request,
        repeated_open.query_focus_request
    );
    Ok(())
}

fn open(state: &mut State) -> TestResult<EguiTextCommandSurfaceSearchPresentation> {
    SearchEventHandler::open(state)?;
    presentation(state)
}

fn presentation(state: &State) -> TestResult<EguiTextCommandSurfaceSearchPresentation> {
    let search = state.search.as_ref().ok_or("search absent")?;
    Ok(search.presentation(Some(1), Some(0), false, state.query_focus_request()))
}

fn assert_first_focus_request(
    state: &State,
    first: &EguiTextCommandSurfaceSearchPresentation,
) -> TestResult {
    assert_eq!(
        first.navigation_focus_scope,
        SearchNavigationFocusScope::AnyTextInputFocused
    );
    assert_eq!(
        first.query_focus_request,
        presentation(state)?.query_focus_request
    );
    let request = first
        .query_focus_request
        .as_ref()
        .ok_or("focus request absent")?;
    assert_eq!(request.token.as_str(), "kle.search.open-focus.1");
    assert!(request.focused);
    Ok(())
}

#[test]
fn exhausted_focus_tokens_do_not_open_or_change_search() -> TestResult {
    let host = FunctionalEditorHost::with_document("needle", false)?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    state.search = None;
    state.query_focus_generation = u64::MAX;
    assert!(matches!(
        SearchEventHandler::open(&mut state),
        Err(crate::HostError::RevisionOverflow)
    ));
    assert!(!state.search_visible);
    assert!(state.search.is_none());
    assert_eq!(state.query_focus_generation, u64::MAX);
    Ok(())
}
