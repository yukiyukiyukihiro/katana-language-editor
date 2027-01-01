use super::{HostError, dispatch, host, pair, plain};
use crate::{host::State, search_events::SearchEventHandler};
use katana_ui_core::molecule::command_chrome::CommandChromeSearchEvent;

#[test]
fn accelerator_close_and_close_requested_have_identical_search_state() -> Result<(), HostError> {
    let host = host()?;
    dispatch(&host, plain(&host))?;
    let shared = host.shared();
    shared.borrow_mut().search_navigation.activate(&(4..7))?;
    let mut expected = shared.borrow().clone();
    SearchEventHandler::apply_events(&mut expected, &[CommandChromeSearchEvent::CloseRequested])?;
    dispatch(&host, pair(&host))?;
    let actual = shared.borrow();
    assert_search_equal(&actual, &expected);
    assert!(!actual.search_visible);
    assert!(actual.search_results.is_none());
    assert_eq!(actual.active_match, None);
    assert!(actual.search_navigation.pending().is_none());
    Ok(())
}

fn assert_search_equal(actual: &State, expected: &State) {
    assert_eq!(actual.search_visible, expected.search_visible);
    assert_eq!(actual.search, expected.search);
    assert_eq!(actual.search_results, expected.search_results);
    assert_eq!(actual.active_match, expected.active_match);
    assert_eq!(
        actual.search_navigation.pending(),
        expected.search_navigation.pending()
    );
}

#[test]
fn both_close_paths_preserve_pending_gutter_scroll() -> Result<(), HostError> {
    let host = host()?;
    dispatch(&host, plain(&host))?;
    let shared = host.shared();
    let revision = host.state().revision;
    shared
        .borrow_mut()
        .search_navigation
        .activate_gutter(0, revision, 0)?;
    let mut expected = shared.borrow().clone();
    let pending = expected.search_navigation.pending();
    assert!(pending.is_some());
    SearchEventHandler::apply_events(&mut expected, &[CommandChromeSearchEvent::CloseRequested])?;
    dispatch(&host, pair(&host))?;
    assert_search_equal(&shared.borrow(), &expected);
    assert_eq!(shared.borrow().search_navigation.pending(), pending);
    dispatch(&host, pair(&host))?;
    assert_eq!(shared.borrow().search_navigation.pending(), pending);
    Ok(())
}
