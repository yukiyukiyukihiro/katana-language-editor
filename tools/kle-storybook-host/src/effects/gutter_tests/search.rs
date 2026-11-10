use super::*;
use crate::search_events::SearchEventHandler;
use katana_ui_core::molecule::{
    command_chrome::CommandChromeSearchEvent, structured::SearchControlStripEvent,
};

#[test]
fn query_and_close_clear_only_search_pending_not_gutter() -> TestResult {
    let host = FunctionalEditorHost::with_document("a\nb", false)?;
    apply(&host, batch(vec![gutter(1)]))?;
    let before = pending(&host)?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    let events = [
        CommandChromeSearchEvent::Strip {
            event: SearchControlStripEvent::SearchQueryChanged("b".into()),
        },
        CommandChromeSearchEvent::CloseRequested,
    ];
    SearchEventHandler::apply_events(&mut state, &events)?;
    assert_eq!(state.search_navigation.pending(), Some(before));
    assert!(!state.search_visible);
    Ok(())
}
