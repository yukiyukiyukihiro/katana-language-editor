use egui::{Event, Key};
use katana_ui_core::egui::text_command_surface::{
    KucInteractionActionClass as Class, KucInteractionLocatorError, KucInteractionSelector,
};
use katana_ui_core::molecule::{
    command_chrome::CommandChromeSearchEvent,
    structured::{SearchControlStripEvent, SearchNavigationDirection},
};

use super::{
    document::assert_document,
    search_input::{
        focus_query_for_regression, open_search, replace_search_query, search_key,
        select_search_query, set_search_text,
    },
    support::{Session, input},
};

#[test]
fn actual_kuc_regex_query_and_enter_are_ordered_and_recoverable() -> Result<(), String> {
    let mut session = Session::new("alpha / alpha", false)?;
    open_search(&mut session)?;
    set_search_text(&mut session, "query", "alpha")?;
    session.click("kle.search:use-regex", Class::SearchControl)?;
    submit_invalid_query_with_enter(&mut session)?;
    assert_settled_invalid_enter(&mut session)?;
    replace_search_query(&mut session, "alpha")?;
    assert_valid_navigation_recovers(&mut session)
}

fn submit_invalid_query_with_enter(session: &mut Session) -> Result<(), String> {
    focus_query_for_regression(session)?;
    select_search_query(session)?;
    let events_before = session.forwarder.search_history.len();
    session.frame(
        input(vec![Event::Text("[".into()), search_key(Key::Enter, true)]),
        |_| {},
    )?;
    session.frame(input(vec![search_key(Key::Enter, false)]), |_| {})?;
    assert_query_then_navigation(session, events_before)?;
    session.accessibility().assert_field("Find", "[")?;
    assert_invalid_regex_error(session)?;
    assert_navigation_disabled(session)?;
    assert_document(session, "alpha / alpha", (13, 13), 1, (0, 0), false)
}

fn assert_valid_navigation_recovers(session: &mut Session) -> Result<(), String> {
    let before = session.state();
    let event_start = session.forwarder.text_history.len();
    session.click("kle.search:next", Class::SearchControl)?;
    super::search_navigation::assert_navigation_result(session, "2 of 2", &before, event_start)?;
    assert_document(session, "alpha / alpha", (13, 13), 1, (0, 0), false)
}

#[test]
fn zero_results_navigation_is_disabled_without_document_changes() -> Result<(), String> {
    let mut session = Session::new("alpha / alpha", false)?;
    open_search(&mut session)?;
    set_search_text(&mut session, "query", "missing")?;
    session.accessibility().assert_status("0 matches")?;
    let before = session.state();
    let mut result = None;
    session.frame(input(Vec::new()), |locator| {
        result = Some(locator.begin_click(KucInteractionSelector::new(
            "kle.search:next",
            Class::SearchControl,
        )));
    })?;
    if !matches!(result, Some(Err(KucInteractionLocatorError::Disabled))) {
        return Err(format!(
            "zero-result Next locator was not disabled: {result:?}"
        ));
    }
    if session.state() != before {
        return Err("zero-result navigation changed document state".into());
    }
    Ok(())
}

fn assert_query_then_navigation(session: &Session, start: usize) -> Result<(), String> {
    let relevant: Vec<_> = session.forwarder.search_history[start..]
        .iter()
        .filter_map(|event| match event {
            CommandChromeSearchEvent::Strip { event } => Some(event),
            CommandChromeSearchEvent::CloseRequested => None,
        })
        .collect();
    if !matches!(relevant.as_slice(), [
        SearchControlStripEvent::SearchQueryChanged(value),
        SearchControlStripEvent::SearchNavigationRequested {
            direction: SearchNavigationDirection::Next
        }
    ] if value == "[")
    {
        return Err(format!(
            "same-frame query/navigation ordering differed: {relevant:?}"
        ));
    }
    Ok(())
}

fn assert_navigation_disabled(session: &mut Session) -> Result<(), String> {
    for control in ["next", "previous", "replace-one", "replace-all"] {
        let mut result = None;
        session.frame(input(Vec::new()), |locator| {
            result = Some(locator.begin_click(KucInteractionSelector::new(
                format!("kle.search:{control}"),
                Class::SearchControl,
            )));
        })?;
        if !matches!(result, Some(Err(KucInteractionLocatorError::Disabled))) {
            return Err(format!(
                "invalid-regex {control} was not disabled: {result:?}"
            ));
        }
    }
    Ok(())
}

fn assert_invalid_regex_error(session: &Session) -> Result<(), String> {
    let diagnostic: Vec<_> = session
        .accessibility()
        .live_nodes()
        .into_iter()
        .filter_map(|(_, node)| node.label().or_else(|| node.value()))
        .filter(|value| !value.is_empty())
        .collect();
    if !diagnostic.iter().any(|value| {
        let value = value.to_ascii_lowercase();
        value.contains("regex parse error") && value.contains("unclosed character class")
    }) {
        return Err(format!(
            "invalid regex error was not exposed in AccessKit: {diagnostic:?}"
        ));
    }
    Ok(())
}

fn assert_settled_invalid_enter(session: &mut Session) -> Result<(), String> {
    let before = session.state();
    let start = session.forwarder.search_history.len();
    session.frame(input(vec![search_key(Key::Enter, true)]), |_| {})?;
    session.frame(input(vec![search_key(Key::Enter, false)]), |_| {})?;
    if session.forwarder.search_history[start..]
        .iter()
        .any(|event| {
            matches!(
                event,
                CommandChromeSearchEvent::Strip {
                    event: SearchControlStripEvent::SearchNavigationRequested { .. }
                }
            )
        })
    {
        return Err("settled invalid query still emitted navigation".into());
    }
    if session.state() != before {
        return Err("settled invalid Enter changed document state".into());
    }
    session.accessibility().assert_field("Find", "[")?;
    assert_invalid_regex_error(session)
}
