use crate::{AppGroupStore, CallerOwnedDocuments, HostError, TextAccessPolicy, WorkspaceAppOwner};
use crate::{
    DocumentAdmissionError, WorkspaceOpenError, WorkspaceSaveInput, WorkspaceSaveReport,
    WorkspaceUnsupportedKind,
};
use serde_json::Error as JsonError;
use std::io::Error as IoError;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootstrapClipboard {
    Disabled,
    System,
}

pub struct WorkspaceBootstrapInput {
    pub documents: CallerOwnedDocuments,
    pub store: AppGroupStore,
    pub workspace: WorkspaceSaveInput,
    pub policy: TextAccessPolicy,
    pub persistent_snapshot: Vec<(String, String)>,
    pub clipboard: BootstrapClipboard,
}

pub struct WorkspaceBootstrap {
    pub owner: WorkspaceAppOwner,
    pub report: WorkspaceBootstrapReport,
}

#[derive(Debug, Error)]
pub enum WorkspaceBootstrapError {
    #[error("bootstrap requires a nonempty workspace root")]
    MissingRoot,
    #[error(transparent)]
    Admission(#[from] DocumentAdmissionError),
    #[error("unexpected bootstrap host error: {0}")]
    Host(#[from] HostError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootstrapSource {
    Disabled,
    State,
    Cache,
    Settings,
    Empty,
}

#[derive(Debug)]
pub enum BootstrapParse {
    V2,
    Legacy,
    Invalid { v2: JsonError, legacy: JsonError },
}

#[derive(Debug)]
pub enum BootstrapLoad {
    Loaded,
    Unloaded,
    UnloadedUnsupported(WorkspaceUnsupportedKind),
    Skipped(WorkspaceOpenError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BootstrapEffect {
    WorkspaceTabScroll(PathBuf),
    SplitInitialization(PathBuf),
    ScrollReset,
    TocReset,
    PreviewRefresh(PathBuf),
    DiagnosticsRefresh,
}

#[derive(Debug)]
pub enum BootstrapEvent {
    StateRead {
        path: PathBuf,
        result: Result<(), IoError>,
    },
    Source(BootstrapSource),
    CacheMigration(WorkspaceSaveReport),
    Parse(BootstrapParse),
    RegistrationSave(WorkspaceSaveReport),
    Exists {
        path: PathBuf,
        exists: bool,
    },
    GroupsPruned,
    CandidateActive(Option<usize>),
    Record {
        path: PathBuf,
        outcome: BootstrapLoad,
    },
    FinalActive(Option<usize>),
    Undelivered(BootstrapEffect),
    OwnerSeeded,
    FinalSave(WorkspaceSaveReport),
}

#[derive(Debug, Default)]
pub struct WorkspaceBootstrapReport {
    pub events: Vec<BootstrapEvent>,
}
