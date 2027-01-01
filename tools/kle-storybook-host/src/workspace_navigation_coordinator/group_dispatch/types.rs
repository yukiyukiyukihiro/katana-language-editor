use crate::{
    AppGroupStore, CallerOwnedDocuments, DocumentAdmissionError, DocumentSelectionReport,
    TextAccessPolicy, TextTabGroups, WorkspaceSaveInput, WorkspaceSaveReport,
};
use std::path::PathBuf;

pub struct GroupDocumentOpenContext<'a> {
    pub groups: &'a mut TextTabGroups,
    pub store: &'a AppGroupStore,
    pub documents: &'a mut CallerOwnedDocuments,
    pub workspace: &'a mut WorkspaceSaveInput,
    pub settings_save_error: &'a mut Option<String>,
    pub policy: TextAccessPolicy,
}

#[derive(Debug)]
pub struct GroupDocumentAddReport {
    pub to_open: Vec<PathBuf>,
    pub save_before_open: Result<WorkspaceSaveReport, DocumentAdmissionError>,
    pub first: Option<DocumentSelectionReport>,
    pub enqueued: Vec<PathBuf>,
}

#[derive(Debug)]
pub struct PendingDocumentOpenReport {
    pub popped: Option<PathBuf>,
    pub selection: Option<DocumentSelectionReport>,
    pub repaint_required: bool,
}

#[derive(Debug)]
pub struct DirectDocumentRestoreReport {
    pub path: PathBuf,
    pub saved_pin: bool,
    pub selection: DocumentSelectionReport,
    pub final_save: Result<WorkspaceSaveReport, DocumentAdmissionError>,
}
