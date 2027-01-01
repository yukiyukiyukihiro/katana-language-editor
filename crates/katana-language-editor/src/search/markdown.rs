use pulldown_cmark::{Event, Options, Parser};

pub(super) fn ranges(text: &str) -> Vec<std::ops::Range<usize>> {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_HEADING_ATTRIBUTES;
    Parser::new_ext(text, options)
        .into_offset_iter()
        .filter_map(|(event, range)| {
            matches!(event, Event::Text(_) | Event::Code(_)).then_some(range)
        })
        .collect()
}
