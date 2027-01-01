use katana_language_editor::search::{
    SearchError,
    workspace_content::{WorkspaceContentOptions, WorkspaceContentQuery},
};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug)]
pub struct WorkspaceContentHit {
    pub path: PathBuf,
    pub line_index: usize,
    pub byte_range: std::ops::Range<usize>,
    pub snippet: String,
}

#[derive(Debug)]
pub struct WorkspaceContentUnreadable {
    pub path: PathBuf,
    pub error: io::Error,
}

#[derive(Debug, Default)]
pub struct WorkspaceContentSearchReport {
    pub hits: Vec<WorkspaceContentHit>,
    pub unreadable: Vec<WorkspaceContentUnreadable>,
}

pub struct WorkspaceContentSearch;

impl WorkspaceContentSearch {
    pub fn search(
        candidate_files: &[PathBuf],
        query: &str,
        options: WorkspaceContentOptions,
        limit: usize,
    ) -> Result<WorkspaceContentSearchReport, SearchError> {
        search_workspace_content(candidate_files, query, options, limit)
    }
}

pub(super) fn search_workspace_content(
    candidate_files: &[PathBuf],
    query: &str,
    options: WorkspaceContentOptions,
    limit: usize,
) -> Result<WorkspaceContentSearchReport, SearchError> {
    let compiled = WorkspaceContentQuery::compile(query, options)?;
    let mut report = WorkspaceContentSearchReport::default();
    if query.is_empty() || limit == 0 {
        return Ok(report);
    }
    for path in sorted_markdown_paths(candidate_files) {
        if report.hits.len() >= limit {
            break;
        }
        search_path(path, &compiled, limit, &mut report);
    }
    Ok(report)
}

fn sorted_markdown_paths(candidate_files: &[PathBuf]) -> Vec<&PathBuf> {
    let mut paths: Vec<_> = candidate_files
        .iter()
        .filter(|path| is_markdown(path))
        .collect();
    paths.sort();
    paths
}

fn search_path(
    path: &Path,
    compiled: &WorkspaceContentQuery,
    limit: usize,
    report: &mut WorkspaceContentSearchReport,
) {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            report.unreadable.push(WorkspaceContentUnreadable {
                path: path.to_path_buf(),
                error,
            });
            return;
        }
    };
    let found = compiled.search_text(&text, limit - report.hits.len());
    report
        .hits
        .extend(found.into_iter().map(|found| WorkspaceContentHit {
            path: path.to_path_buf(),
            line_index: found.line_index,
            byte_range: found.byte_range,
            snippet: found.snippet,
        }));
}

pub(super) fn is_markdown(path: &Path) -> bool {
    path.extension().is_some_and(|extension| {
        extension.eq_ignore_ascii_case("md") || extension.eq_ignore_ascii_case("markdown")
    })
}

#[cfg(test)]
#[path = "workspace_content/tests.rs"]
mod tests;
