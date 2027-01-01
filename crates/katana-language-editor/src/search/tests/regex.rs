use super::{options, snapshot};
use crate::editing::ByteSelection;
use crate::search::{SearchEngine, SearchOptions, SearchScope};
use std::error::Error;

fn context_replacement(scope: SearchScope) -> Result<String, Box<dyn Error>> {
    let doc = snapshot("ba", ByteSelection::new(0, 0), 1, false)?;
    let opts = SearchOptions {
        regex: true,
        scope,
        ..SearchOptions::default()
    };
    let found = SearchEngine::search(&doc, r"(\b(a))|a", opts)?;
    Ok(SearchEngine::replace_all(&doc, &found, "$2")?
        .apply(&doc)?
        .text()
        .to_owned())
}

#[test]
fn regex_captures_keep_source_context() -> Result<(), Box<dyn Error>> {
    assert_eq!(context_replacement(SearchScope::Source)?, "b");
    Ok(())
}

#[test]
fn markdown_regex_captures_keep_segment_context() -> Result<(), Box<dyn Error>> {
    assert_eq!(context_replacement(SearchScope::MarkdownText)?, "b");
    Ok(())
}

#[test]
fn literal_replacement_keeps_dollar_text() -> Result<(), Box<dyn Error>> {
    let doc = snapshot("a a", ByteSelection::new(0, 0), 1, false)?;
    let found = SearchEngine::search(&doc, "a", options(SearchScope::Source))?;
    assert_eq!(
        SearchEngine::replace_all(&doc, &found, "$1")?
            .apply(&doc)?
            .text(),
        "$1 $1"
    );
    Ok(())
}
