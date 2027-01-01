pub use crate::workspace_search::{
    WorkspaceSearchEntry as FilenameEntry, WorkspaceSearchSnapshot as FilenameWorkspace,
};
use katana_language_editor::search::filename::FilenameOptions;

/// Query/options/filter文字列は全て入力後の値。Snapshotとは入力世代が異なる。
#[derive(Debug, Clone, Copy)]
pub struct FilenameSearchInput<'a> {
    pub query: &'a str,
    pub options: FilenameOptions,
    pub include: &'a str,
    pub exclude: &'a str,
    pub workspace: Option<&'a FilenameWorkspace>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilenameSearchOutcome {
    Unchanged,
    Cleared,
    Recomputed,
    RetainedWithoutWorkspace,
}
