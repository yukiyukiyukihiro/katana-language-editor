use crate::workspace_markdown_dialog::{
    WorkspaceMarkdownDialogError, WorkspaceMarkdownHistoryError, WorkspaceMarkdownSelectionError,
};
use crate::{
    DocumentSelectionReport, FilenameDialogInputError, FilenameDialogLabels,
    FilenameDialogProjectionError, WorkspaceOperation, WorkspaceOwnerFault,
};
use katana_ui_core::egui::text_command_surface::SelectionDialogProjectionError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceDialogLabels {
    pub filename: FilenameDialogLabels,
    pub filename_query_hint: String,
    pub filename_include_hint: String,
    pub filename_exclude_hint: String,
    pub markdown_mode: String,
    pub markdown_query_hint: String,
    pub markdown_history_heading: String,
    pub markdown_line_prefix: String,
}

#[derive(Debug)]
pub enum WorkspaceDialogOutcome {
    Updated,
    Closed,
    Selection(WorkspaceOperation<DocumentSelectionReport>),
    MissingFilename,
}

#[derive(Debug, thiserror::Error)]
pub enum WorkspaceDialogError {
    #[error("no displayed search dialog projection")]
    MissingProjection,
    #[error("search dialog revision overflow")]
    RevisionOverflow,
    #[error("search dialog event does not match the displayed revision")]
    StaleRevision,
    #[error("search dialog is closed")]
    Closed,
    #[error("unknown search dialog mode")]
    UnknownMode,
    #[error("search dialog mode is not active in this frame")]
    ModeNotActive,
    #[error("unsupported search dialog operation")]
    UnsupportedOperation,
    #[error("history was not offered by this projection")]
    HistoryNotOffered,
    #[error(transparent)]
    FilenameInput(#[from] FilenameDialogInputError),
    #[error(transparent)]
    FilenameProjection(#[from] FilenameDialogProjectionError),
    #[error(transparent)]
    MarkdownInput(#[from] WorkspaceMarkdownDialogError),
    #[error(transparent)]
    MarkdownProjection(#[from] WorkspaceMarkdownSelectionError),
    #[error(transparent)]
    History(#[from] WorkspaceMarkdownHistoryError),
    #[error(transparent)]
    Kuc(#[from] SelectionDialogProjectionError),
    #[error(transparent)]
    Owner(#[from] WorkspaceOwnerFault),
}
