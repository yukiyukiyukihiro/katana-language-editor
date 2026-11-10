use super::{
    SearchError, SearchMatch, SearchOptions, SearchResults, SearchScope, build_regex, markdown,
};
use crate::editing::DocumentSnapshot;

pub(super) fn search(
    snapshot: &DocumentSnapshot,
    query: &str,
    options: SearchOptions,
) -> Result<SearchResults, SearchError> {
    let text = snapshot.text();
    let segments = segments(text, options.scope);
    let regex = build_regex(query, options)?;
    let mut matches = collect_matches(text, &segments, &regex, query.is_empty());
    matches.sort_by_key(|m| (m.range.start, m.range.end));
    matches.dedup_by(|a, b| a.range == b.range);
    Ok(SearchResults {
        text: text.to_owned(),
        revision: snapshot.revision(),
        query: query.to_owned(),
        options,
        matches,
        segments,
    })
}

fn segments(text: &str, scope: SearchScope) -> Vec<std::ops::Range<usize>> {
    match scope {
        SearchScope::Source => std::iter::once(0..text.len()).collect(),
        SearchScope::MarkdownText => markdown::ranges(text),
    }
}

fn collect_matches(
    text: &str,
    segments: &[std::ops::Range<usize>],
    regex: &regex::Regex,
    empty_query: bool,
) -> Vec<SearchMatch> {
    let mut matches = Vec::new();
    if !empty_query {
        for segment in segments {
            for found in regex.find_iter(&text[segment.clone()]) {
                matches.push(SearchMatch {
                    range: segment.start + found.start()..segment.start + found.end(),
                });
            }
        }
    }
    matches
}

pub(super) fn navigate(
    len: usize,
    current: Option<usize>,
    forward: bool,
) -> Result<Option<usize>, SearchError> {
    if let Some(index) = current
        && index >= len
    {
        return Err(SearchError::InvalidMatchIndex(index));
    }
    if len == 0 {
        return Ok(None);
    }
    Ok(Some(match (current, forward) {
        (None, true) => 0,
        (None, false) => len - 1,
        (Some(i), true) if i + 1 < len => i + 1,
        (Some(_), true) => 0,
        (Some(i), false) if i > 0 => i - 1,
        (Some(_), false) => len - 1,
    }))
}
