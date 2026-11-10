use super::{options, snapshot};
use crate::editing::ByteSelection;
use crate::search::{SearchEngine, SearchScope};
use regex::RegexBuilder;
use std::error::Error;

fn oracle_ranges(text: &str, query: &str) -> Result<Vec<std::ops::Range<usize>>, Box<dyn Error>> {
    let regex = RegexBuilder::new(&regex::escape(query))
        .case_insensitive(true)
        .build()?;
    let flags = pulldown_cmark::Options::ENABLE_TABLES
        | pulldown_cmark::Options::ENABLE_FOOTNOTES
        | pulldown_cmark::Options::ENABLE_STRIKETHROUGH
        | pulldown_cmark::Options::ENABLE_TASKLISTS
        | pulldown_cmark::Options::ENABLE_HEADING_ATTRIBUTES;
    let mut ranges = Vec::new();
    for (event, range) in pulldown_cmark::Parser::new_ext(text, flags).into_offset_iter() {
        if matches!(
            event,
            pulldown_cmark::Event::Text(_) | pulldown_cmark::Event::Code(_)
        ) {
            ranges.extend(
                regex
                    .find_iter(&text[range.clone()])
                    .map(|m| range.start + m.start()..range.start + m.end()),
            );
        }
    }
    ranges.sort_by_key(|range| (range.start, range.end));
    ranges.dedup();
    Ok(ranges)
}

#[test]
fn markdown_scope_includes_text_and_code_events() -> Result<(), Box<dyn Error>> {
    let text = "[needle](https://needle.test) `needle` <b title=\"needle\">bold</b>\n\nneedle";
    let doc = snapshot(text, ByteSelection::new(0, 0), 1, false)?;
    let found = SearchEngine::search(&doc, "needle", options(SearchScope::MarkdownText))?;
    assert_eq!(found.matches().len(), 3);
    assert!(
        found
            .matches()
            .iter()
            .all(|m| &text[m.range.clone()] == "needle")
    );
    Ok(())
}

#[test]
fn markdown_ranges_match_fixed_event_oracle() -> Result<(), Box<dyn Error>> {
    let text = "[needle](https://needle.test) `needle` <b title=\"needle\">bold</b>\n\nneedle";
    let doc = snapshot(text, ByteSelection::new(0, 0), 1, false)?;
    for query in ["needle", "`needle`", "bold", "https", "title"] {
        let actual = SearchEngine::search(&doc, query, options(SearchScope::MarkdownText))?;
        let actual = actual
            .matches()
            .iter()
            .map(|m| m.range.clone())
            .collect::<Vec<_>>();
        assert_eq!(actual, oracle_ranges(text, query)?);
    }
    Ok(())
}
