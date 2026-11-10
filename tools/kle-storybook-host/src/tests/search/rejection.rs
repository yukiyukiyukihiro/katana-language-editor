use super::{CommandChromeSearchEvent, SearchEventHandler, Strip, query};
use crate::host::{FunctionalEditorHost, HostError, State};
use katana_language_editor::{
    editing::{ByteSelection, DocumentSnapshot, EditingError},
    search::SearchError,
};
use katana_ui_core::molecule::structured::SearchReplaceScope as Scope;

#[test]
fn readonly_and_stale_search_events_reject_even_same_text_replacements() -> Result<(), String> {
    for (read_only, stale) in [(true, false), (false, true)] {
        let host = FunctionalEditorHost::with_document("語 語", read_only)
            .map_err(|error| error.to_string())?;
        let shared = host.shared();
        let mut state = shared.borrow_mut();
        query(&mut state, "語")?;
        if stale {
            state.snapshot = DocumentSnapshot::new("語 語", ByteSelection::new(7, 3), 2, false)
                .map_err(|error| error.to_string())?;
        }
        assert_rejected_replacements(&mut state, stale);
    }
    Ok(())
}

fn assert_rejected_replacements(state: &mut State, stale: bool) {
    let before = state.snapshot().clone();
    for scope in [Scope::One, Scope::All] {
        let event = Strip::ReplaceRequested {
            scope,
            value: "語".into(),
        };
        let result =
            SearchEventHandler::apply_events(state, &[CommandChromeSearchEvent::Strip { event }]);
        assert_replacement_error(result, stale);
        assert_eq!(state.snapshot(), &before);
        assert_eq!((state.history.undo_len(), state.history.redo_len()), (0, 0));
    }
}

fn assert_replacement_error(result: Result<(), HostError>, stale: bool) {
    if stale {
        assert!(matches!(
            result,
            Err(HostError::Search(SearchError::StaleResults))
        ));
    } else {
        assert!(matches!(
            result,
            Err(HostError::Search(SearchError::Editing(
                EditingError::ReadOnly
            )))
        ));
    }
}
