use super::{SearchError, SearchResults, build_regex};
use crate::editing::{DocumentSnapshot, EditTransaction};
use std::collections::HashSet;
use std::ops::Range;

type Edit = (Range<usize>, String);

pub(super) fn replace(
    snapshot: &DocumentSnapshot,
    results: &SearchResults,
    current: Option<usize>,
    replacement: &str,
) -> Result<EditTransaction, SearchError> {
    validate(snapshot, results, current)?;
    let regex = build_regex(&results.query, results.options)?;
    let edits = collect_edits(results, current, replacement, &regex)?;
    let text = apply_edits(snapshot.text(), &edits);
    let selection = snapshot
        .selection()
        .preserve_character_indices(snapshot.text(), &text)?;
    Ok(EditTransaction::new(snapshot, text, selection)?)
}

fn validate(
    snapshot: &DocumentSnapshot,
    results: &SearchResults,
    current: Option<usize>,
) -> Result<(), SearchError> {
    if snapshot.revision() != results.revision || snapshot.text() != results.text {
        return Err(SearchError::StaleResults);
    }
    if snapshot.is_read_only() {
        return Err(crate::editing::EditingError::ReadOnly.into());
    }
    if let Some(index) = current
        && index >= results.matches.len()
    {
        return Err(SearchError::InvalidMatchIndex(index));
    }
    Ok(())
}

fn collect_edits(
    results: &SearchResults,
    current: Option<usize>,
    replacement: &str,
    regex: &regex::Regex,
) -> Result<Vec<Edit>, SearchError> {
    let selected = current.map_or_else(
        || (0..results.matches.len()).collect::<Vec<_>>(),
        |index| vec![index],
    );
    if !results.options.regex {
        return Ok(selected
            .into_iter()
            .map(|i| (results.matches[i].range.clone(), replacement.to_owned()))
            .collect());
    }
    collect_regex_edits(results, &selected, replacement, regex)
}

fn collect_regex_edits(
    results: &SearchResults,
    selected: &[usize],
    template: &str,
    regex: &regex::Regex,
) -> Result<Vec<Edit>, SearchError> {
    let mut pending: HashSet<_> = selected
        .iter()
        .map(|&i| (results.matches[i].range.start, results.matches[i].range.end))
        .collect();
    let mut edits = Vec::with_capacity(selected.len());
    for segment in &results.segments {
        for captures in regex.captures_iter(&results.text[segment.clone()]) {
            let whole = captures.get(0).ok_or(SearchError::InvalidMatchRange)?;
            let range = segment.start + whole.start()..segment.start + whole.end();
            if pending.remove(&(range.start, range.end)) {
                let mut inserted = String::new();
                captures.expand(template, &mut inserted);
                edits.push((range, inserted));
            }
        }
    }
    if !pending.is_empty() {
        return Err(SearchError::InvalidMatchRange);
    }
    edits.sort_by_key(|(range, _)| (range.start, range.end));
    Ok(edits)
}

fn apply_edits(source: &str, edits: &[Edit]) -> String {
    let mut text = String::with_capacity(source.len());
    let mut cursor = 0;
    for (range, inserted) in edits {
        text.push_str(&source[cursor..range.start]);
        text.push_str(inserted);
        cursor = range.end;
    }
    text.push_str(&source[cursor..]);
    text
}
