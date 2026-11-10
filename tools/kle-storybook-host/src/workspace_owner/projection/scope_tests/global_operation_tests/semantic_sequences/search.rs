use super::{NoticeCase, TestResult};
use crate::{FunctionalEditorHost, event_batch::EventBatch, host::State};
use katana_ui_core::molecule::{
    command_chrome::CommandChromeSearchEvent,
    structured::{SearchControlStripEvent, SearchOptionKind},
};

const SEARCH_QUERY: &str = "abc";

pub(super) fn configure(case: &NoticeCase) -> TestResult {
    let mut events = vec![
        SearchControlStripEvent::SearchQueryChanged(SEARCH_QUERY.into()),
        SearchControlStripEvent::ReplaceValueChanged("replacement".into()),
    ];
    events.extend(options());
    case.dispatch(EventBatch {
        text: Vec::new(),
        toolbar: Vec::new(),
        search: events
            .into_iter()
            .map(|event| CommandChromeSearchEvent::Strip { event })
            .collect(),
    })
}

fn options() -> impl IntoIterator<Item = SearchControlStripEvent> {
    [
        SearchOptionKind::MatchCase,
        SearchOptionKind::WholeWord,
        SearchOptionKind::UseRegex,
    ]
    .map(|option| SearchControlStripEvent::SearchOptionChanged {
        option,
        enabled: true,
    })
}

pub(super) fn assert_current_and_session(case: &NoticeCase, visible: bool) -> TestResult {
    let shared = case.host.shared();
    {
        let state = shared.try_borrow()?;
        settings(&state, visible)?;
        results(&state, visible)?;
    }
    let probe = FunctionalEditorHost::with_document("unrelated", false)?;
    let shared = probe.shared();
    let mut state = shared.try_borrow_mut()?;
    case.owner.try_borrow()?.document_search.install(&mut state);
    settings(&state, visible)
}

fn settings(state: &State, visible: bool) -> TestResult {
    let search = state.search.as_ref().ok_or("search settings missing")?;
    assert_eq!(search.query, "abc");
    assert_eq!(search.replacement, "replacement");
    assert!(search.case_sensitive);
    assert!(search.whole_word);
    assert!(search.regex);
    assert_eq!(search.validation_error, None);
    assert_eq!(state.search_visible, visible);
    Ok(())
}

fn results(state: &State, visible: bool) -> TestResult {
    if visible {
        let results = state
            .search_results
            .as_ref()
            .ok_or("search results missing")?;
        let ranges: Vec<_> = results
            .matches()
            .iter()
            .map(|hit| hit.range.clone())
            .collect();
        assert_eq!(ranges, vec![0..SEARCH_QUERY.len()]);
        assert_eq!(state.active_match, Some(0));
    } else {
        assert!(state.search_results.is_none());
        assert_eq!(state.active_match, None);
    }
    assert!(state.search_navigation.pending().is_none());
    Ok(())
}
