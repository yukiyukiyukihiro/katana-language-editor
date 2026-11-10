mod boundaries;
mod matching;
mod public_api;
mod text_shapes;

use crate::search::workspace_content::WorkspaceContentQuery;
use std::ops::Range;

fn assert_matches(
    query: &WorkspaceContentQuery,
    text: &str,
    remaining_limit: usize,
    expected: &[(usize, Range<usize>, &str)],
) {
    let found = query.search_text(text, remaining_limit);
    let actual = found
        .iter()
        .map(|item| {
            (
                item.line_index,
                item.byte_range.clone(),
                item.snippet.as_str(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(actual.as_slice(), expected);
}
