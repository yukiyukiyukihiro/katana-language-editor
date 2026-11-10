use super::super::history::{WorkspaceMarkdownHistoryActions, WorkspaceMarkdownHistoryError};
use katana_ui_core::egui::text_command_surface::{
    KucDialogTarget, SearchHighlightProjectionError, SearchResultMode,
    SelectionDialogProjectionError,
};
use std::path::PathBuf;

#[derive(Debug)]
pub struct WorkspaceMarkdownModeLabels<'a> {
    pub mode: &'a str,
    pub match_case: &'a str,
    pub match_word: &'a str,
    pub use_regex: &'a str,
    pub line_prefix: &'a str,
}

#[derive(Debug)]
pub struct WorkspaceMarkdownModeProjection {
    pub mode: SearchResultMode,
    pub results: WorkspaceMarkdownResultSelection,
    pub history: Option<WorkspaceMarkdownHistoryActions>,
}

#[derive(Debug)]
pub struct WorkspaceMarkdownResultSelection {
    pub(super) revision: u64,
    pub(super) targets: Vec<(KucDialogTarget, PathBuf, usize)>,
}

#[derive(Debug, thiserror::Error)]
pub enum WorkspaceMarkdownSelectionError {
    #[error("markdown result revision does not match the projection")]
    StaleRevision { expected: u64, received: u64 },
    #[error("unknown markdown result mode")]
    UnknownMode,
    #[error("unknown markdown result target")]
    UnknownTarget,
    #[error("unsupported markdown result operation")]
    UnsupportedOperation,
    #[error("markdown result row index exceeds u64")]
    RowOverflow,
    #[error(transparent)]
    Kuc(#[from] SelectionDialogProjectionError),
    #[error(transparent)]
    Highlight(#[from] SearchHighlightProjectionError),
    #[error(transparent)]
    History(#[from] WorkspaceMarkdownHistoryError),
}
