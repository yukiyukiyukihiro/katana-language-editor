use crate::{host::FunctionalEditorHost, search_events::SearchEventHandler};
use katana_ui_core::molecule::{
    command_chrome::CommandChromeSearchEvent, structured::SearchControlStripEvent,
};
use std::error::Error;

#[test]
fn markdown_text_scope_is_used_for_host_search_events() -> Result<(), Box<dyn Error>> {
    let document = "[VisibleLabel](https://url-only.test) <b title=\"attribute-only\">本文日本語⭐️</b> **BoldText** `InlineCode`\n\n```rust\nfn fenced_code() {}\n```";
    let host = FunctionalEditorHost::with_document(document, false)?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();

    for query in [
        "VisibleLabel",
        "本文日本語⭐️",
        "BoldText",
        "InlineCode",
        "fenced_code",
    ] {
        assert_single_match(&mut state, document, query)?;
    }
    for query in [
        "https://url-only.test",
        "url-only",
        "attribute-only",
        "**",
        "```",
    ] {
        assert_no_matches(&mut state, query)?;
    }
    Ok(())
}

fn assert_single_match(
    state: &mut crate::host::State,
    document: &str,
    query: &str,
) -> Result<(), Box<dyn Error>> {
    search(state, query)?;
    let results = state
        .search_results
        .as_ref()
        .ok_or("search results absent")?;
    assert_eq!(results.matches().len(), 1, "query: {query}");
    assert_eq!(&document[results.matches()[0].range.clone()], query);
    Ok(())
}

fn assert_no_matches(state: &mut crate::host::State, query: &str) -> Result<(), Box<dyn Error>> {
    search(state, query)?;
    let results = state
        .search_results
        .as_ref()
        .ok_or("search results absent")?;
    assert!(results.matches().is_empty(), "query: {query}");
    Ok(())
}

fn search(state: &mut crate::host::State, query: &str) -> Result<(), Box<dyn Error>> {
    SearchEventHandler::apply_events(
        state,
        &[CommandChromeSearchEvent::Strip {
            event: SearchControlStripEvent::SearchQueryChanged(query.to_owned()),
        }],
    )?;
    Ok(())
}
