use crate::WorkspaceSearchSnapshot;
use katana_language_editor::search::workspace_content::WorkspaceContentOptions;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy)]
pub struct WorkspaceMarkdownSearchInput<'a> {
    pub query: &'a str,
    pub options: WorkspaceContentOptions,
    pub workspace: Option<&'a WorkspaceSearchSnapshot>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceMarkdownSearchTrigger {
    Passive,
    InputChanged,
    HistoryNavigated,
    Submitted,
    HistorySelected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceMarkdownSearchOutcome {
    Unchanged,
    Cleared,
    Recomputed,
    InvalidQuery,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct CacheKey {
    query: String,
    options: WorkspaceContentOptions,
    root: Option<PathBuf>,
}

impl From<&WorkspaceMarkdownSearchInput<'_>> for CacheKey {
    fn from(input: &WorkspaceMarkdownSearchInput<'_>) -> Self {
        Self {
            query: input.query.to_owned(),
            options: input.options,
            root: input.workspace.map(|workspace| workspace.root.clone()),
        }
    }
}

impl CacheKey {
    pub(super) fn should_refresh(
        &self,
        previous: Option<&Self>,
        trigger: WorkspaceMarkdownSearchTrigger,
    ) -> bool {
        if trigger == WorkspaceMarkdownSearchTrigger::HistorySelected {
            return true;
        }
        if previous == Some(self) {
            return false;
        }
        !self.query.is_empty() || trigger != WorkspaceMarkdownSearchTrigger::Passive
    }
}
