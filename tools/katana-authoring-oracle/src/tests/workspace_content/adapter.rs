use std::fs;
use std::ops::Range;
use std::path::PathBuf;

use katana_core::Workspace;
use katana_core::search::WorkspaceSearchOps;
use katana_language_editor::search::SearchError;
use katana_language_editor::search::workspace_content::{
    WorkspaceContentOptions, WorkspaceContentQuery,
};

use super::TestResult;

pub(super) type Hit = (PathBuf, usize, Range<usize>, String);

pub(super) struct Comparison {
    pub actual: Vec<Hit>,
    pub expected: Vec<Hit>,
    context: String,
}

pub(super) fn options(bits: u8) -> WorkspaceContentOptions {
    WorkspaceContentOptions::new()
        .with_case_sensitive(bits & 1 != 0)
        .with_whole_word(bits & 2 != 0)
        .with_regex(bits & 4 != 0)
}

pub(super) fn reference(
    workspace: &Workspace,
    query: &str,
    options: WorkspaceContentOptions,
    limit: usize,
) -> Vec<Hit> {
    WorkspaceSearchOps::search_workspace(
        workspace,
        query,
        options.case_sensitive,
        options.whole_word,
        options.regex,
        limit,
    )
    .into_iter()
    .map(|hit| {
        (
            hit.file_path,
            hit.line_number,
            hit.start_col..hit.end_col,
            hit.snippet,
        )
    })
    .collect()
}

/* WHY: これは差分比較専用の接続であり、production hostの走査・buffer選択・UIを証明しない。 */
pub(super) fn translated(
    workspace: &Workspace,
    query: &str,
    options: WorkspaceContentOptions,
    limit: usize,
) -> Result<Vec<Hit>, SearchError> {
    let query = WorkspaceContentQuery::compile(query, options)?;
    let mut paths = workspace.collect_all_markdown_file_paths();
    paths.sort();
    let mut hits = Vec::new();
    for path in paths {
        let remaining = limit.saturating_sub(hits.len());
        if remaining == 0 {
            break;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        hits.extend(
            query
                .search_text(&text, remaining)
                .into_iter()
                .map(|hit| (path.clone(), hit.line_index, hit.byte_range, hit.snippet)),
        );
    }
    Ok(hits)
}

pub(super) fn compare(
    workspace: &Workspace,
    query: &str,
    options: WorkspaceContentOptions,
    limit: usize,
) -> TestResult<Comparison> {
    Ok(Comparison {
        expected: reference(workspace, query, options, limit),
        actual: translated(workspace, query, options, limit)?,
        context: format!("query={query:?}, options={options:?}, global_limit={limit}"),
    })
}

pub(super) fn assert_matches(comparisons: &[Comparison]) {
    for comparison in comparisons {
        assert_eq!(
            comparison.actual, comparison.expected,
            "{}",
            comparison.context
        );
    }
}
