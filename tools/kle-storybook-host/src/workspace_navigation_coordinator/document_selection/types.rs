use crate::{
    AppGroupStore, CallerOwnedDocuments, DocumentAdmissionError, HostError, TextTabGroups,
    WorkspaceSaveInput, WorkspaceSaveReport, WorkspaceUnsupportedKind,
};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionIntent {
    Foreground,
    Background,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextAccessPolicy {
    pub read_only: bool,
}

pub struct DocumentOpenContext<'a> {
    pub groups: &'a TextTabGroups,
    pub store: &'a AppGroupStore,
    pub documents: &'a mut CallerOwnedDocuments,
    pub workspace: &'a mut WorkspaceSaveInput,
    pub settings_save_error: &'a mut Option<String>,
    pub policy: TextAccessPolicy,
}

#[derive(Debug, thiserror::Error)]
pub enum DocumentSelectionError {
    #[error("could not load {requested_path:?}: {source}")]
    Host {
        requested_path: PathBuf,
        #[source]
        source: HostError,
    },
    #[error("registered slot {slot} is outside registry length {len}")]
    InvalidSlot { slot: usize, len: usize },
    #[error("slot {slot} path {registered:?} differs from request {requested:?}")]
    PathMismatch {
        slot: usize,
        registered: PathBuf,
        requested: PathBuf,
    },
    #[error("new document activation returned unexpected {activation:?}")]
    UnexpectedActivation { activation: crate::Activation },
}

#[derive(Debug)]
pub enum DocumentSelectionOutcome {
    OpenedText,
    ReusedText,
    AppendedUnloaded,
    BackgroundExisting,
    RetainedUnloaded(DocumentSelectionError),
    RetainedVirtualUnloaded,
    ForegroundLoadFailed(DocumentSelectionError),
    Unsupported(WorkspaceUnsupportedKind),
    InternalFailure(DocumentSelectionError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnavailableDocumentEffect {
    Preview,
    SplitInitialization,
    Diagnostics,
    ScrollToActiveTab,
    TocReset,
    GlobalDocumentSearch,
    KucLease,
    CannotOpenStatus,
}

#[derive(Debug)]
pub struct DocumentSelectionReport {
    pub outcome: DocumentSelectionOutcome,
    pub append_save: Option<Result<WorkspaceSaveReport, DocumentAdmissionError>>,
    pub unavailable: Vec<UnavailableDocumentEffect>,
}
