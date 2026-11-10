mod model;

pub use model::{
    WorkspaceMarkdownSearchInput, WorkspaceMarkdownSearchOutcome, WorkspaceMarkdownSearchTrigger,
};

use crate::{WorkspaceContentSearch, WorkspaceContentSearchReport};
use katana_language_editor::search::{SearchError, query_history::QueryHistory};
use model::CacheKey;

const RESULT_LIMIT: usize = 50;
const HISTORY_LIMIT: usize = 10;

#[derive(Debug, Default)]
pub struct WorkspaceMarkdownSearchState {
    key: Option<CacheKey>,
    report: WorkspaceContentSearchReport,
    history: QueryHistory,
    validation: Option<SearchError>,
}

impl WorkspaceMarkdownSearchState {
    pub fn report(&self) -> &WorkspaceContentSearchReport {
        &self.report
    }

    pub fn history(&self) -> &[String] {
        self.history.terms()
    }

    pub fn validation(&self) -> Option<&SearchError> {
        self.validation.as_ref()
    }

    pub fn remove_history(&mut self, term: &str) {
        self.history.remove(term);
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
    }

    pub fn clear_workspace_results(&mut self) {
        self.key = None;
        self.report = WorkspaceContentSearchReport::default();
    }

    pub fn update(
        &mut self,
        input: WorkspaceMarkdownSearchInput<'_>,
        trigger: WorkspaceMarkdownSearchTrigger,
    ) -> Result<WorkspaceMarkdownSearchOutcome, SearchError> {
        let key = CacheKey::from(&input);
        if !key.should_refresh(self.key.as_ref(), trigger) {
            return Ok(WorkspaceMarkdownSearchOutcome::Unchanged);
        }
        self.refresh(input, key)
    }

    fn refresh(
        &mut self,
        input: WorkspaceMarkdownSearchInput<'_>,
        key: CacheKey,
    ) -> Result<WorkspaceMarkdownSearchOutcome, SearchError> {
        if input.query.is_empty() {
            return Ok(self.clear_query_results(Some(key)));
        }
        let Some(workspace) = input.workspace else {
            return Ok(self.clear_query_results(None));
        };
        let result = WorkspaceContentSearch::search(
            &workspace.candidate_files(),
            input.query,
            input.options,
            RESULT_LIMIT,
        );
        let (report, validation) = match result {
            Ok(report) => (report, None),
            Err(error @ SearchError::Regex(_)) => {
                (WorkspaceContentSearchReport::default(), Some(error))
            }
            Err(error) => return Err(error),
        };
        Ok(self.store_results(key, input.query, report, validation))
    }

    fn clear_query_results(&mut self, key: Option<CacheKey>) -> WorkspaceMarkdownSearchOutcome {
        self.key = key;
        self.report = WorkspaceContentSearchReport::default();
        self.validation = None;
        WorkspaceMarkdownSearchOutcome::Cleared
    }

    fn store_results(
        &mut self,
        key: CacheKey,
        query: &str,
        report: WorkspaceContentSearchReport,
        validation: Option<SearchError>,
    ) -> WorkspaceMarkdownSearchOutcome {
        self.key = Some(key);
        self.report = report;
        self.validation = validation;
        self.history.remember(query, HISTORY_LIMIT);
        if self.validation.is_some() {
            return WorkspaceMarkdownSearchOutcome::InvalidQuery;
        }
        WorkspaceMarkdownSearchOutcome::Recomputed
    }
}

#[cfg(test)]
mod tests;
