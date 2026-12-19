use super::{WorkspaceAppOwner, WorkspaceCloseRequest, WorkspaceOperation, WorkspaceOwnerFault};
use crate::{
    DocumentAdmissionError, DocumentSelectionReport, SelectionIntent, WorkspaceSaveReport,
};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceBulkClose {
    Others(usize),
    All,
    Right(usize),
    Left(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceOwnerUnavailable {
    ConfirmClosePolicy,
    DirtyConfirmationUi,
    ClosedDocumentDiagnostics,
    ClosedTabPreviews,
    MissingPendingDocument,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceCloseOutcome {
    Pinned,
    PendingConfirmation { index: usize },
    Closed { path: Option<PathBuf> },
    BulkProcessed,
    InvalidOthersIndex,
    Unavailable(WorkspaceOwnerUnavailable),
}

#[derive(Debug)]
pub struct WorkspaceCloseReport {
    pub outcome: WorkspaceCloseOutcome,
    pub persistence: Option<Result<WorkspaceSaveReport, DocumentAdmissionError>>,
    pub unavailable: Vec<WorkspaceOwnerUnavailable>,
    pub reselected_active: Option<Box<DocumentSelectionReport>>,
}

impl WorkspaceCloseReport {
    fn unchanged(outcome: WorkspaceCloseOutcome) -> Self {
        Self {
            outcome,
            persistence: None,
            unavailable: Vec::new(),
            reselected_active: None,
        }
    }
}

impl WorkspaceAppOwner {
    pub fn request_close_document(
        &mut self,
        index: usize,
    ) -> Result<WorkspaceOperation<WorkspaceCloseReport>, WorkspaceOwnerFault> {
        self.run(|owner| owner.normal_close(index))
    }

    fn normal_close(&mut self, index: usize) -> WorkspaceCloseReport {
        let document = self.coordinator.registry_for_owner().owner_document(index);
        if let Some((true, _)) = document {
            return WorkspaceCloseReport::unchanged(WorkspaceCloseOutcome::Pinned);
        }
        if document.is_some_and(|(_, dirty)| dirty) {
            let settings = self.context.documents.settings();
            let policy = settings
                .pointer("/behavior/confirm_close_dirty_tab")
                .and_then(|v| v.as_bool());
            match policy {
                Some(true) => return self.defer_dirty_close(index),
                Some(false) => (),
                None => {
                    return WorkspaceCloseReport::unchanged(WorkspaceCloseOutcome::Unavailable(
                        WorkspaceOwnerUnavailable::ConfirmClosePolicy,
                    ));
                }
            }
        }
        self.force_close_model(index)
    }

    fn defer_dirty_close(&mut self, index: usize) -> WorkspaceCloseReport {
        let Some((record, _, _)) = self
            .coordinator
            .registry_for_owner()
            .owner_tab_record(index)
        else {
            return WorkspaceCloseReport::unchanged(WorkspaceCloseOutcome::Unavailable(
                WorkspaceOwnerUnavailable::MissingPendingDocument,
            ));
        };
        self.pending_close_confirm = Some(WorkspaceCloseRequest::new(record, index));
        WorkspaceCloseReport {
            outcome: WorkspaceCloseOutcome::PendingConfirmation { index },
            persistence: None,
            unavailable: vec![WorkspaceOwnerUnavailable::DirtyConfirmationUi],
            reselected_active: None,
        }
    }

    pub fn force_close_document(
        &mut self,
        index: usize,
    ) -> Result<WorkspaceOperation<WorkspaceCloseReport>, WorkspaceOwnerFault> {
        self.run(|owner| {
            owner.pending_close_confirm = None;
            owner.force_close_model(index)
        })
    }

    pub(super) fn force_close_model(&mut self, index: usize) -> WorkspaceCloseReport {
        let path = self.coordinator.force_close_for_owner(index);
        if let Some(path) = &path {
            self.context.groups.remove_member(path);
        }
        let mut unavailable = vec![WorkspaceOwnerUnavailable::ClosedTabPreviews];
        if path.is_some() {
            unavailable.push(WorkspaceOwnerUnavailable::ClosedDocumentDiagnostics);
        }
        WorkspaceCloseReport {
            outcome: WorkspaceCloseOutcome::Closed { path },
            persistence: Some(self.save_owner()),
            unavailable,
            reselected_active: None,
        }
    }

    pub fn close_documents_bulk(
        &mut self,
        action: WorkspaceBulkClose,
    ) -> Result<WorkspaceOperation<WorkspaceCloseReport>, WorkspaceOwnerFault> {
        self.run(|owner| owner.bulk_close_model(action))
    }

    pub(super) fn close_bulk_from_tab(
        &mut self,
        action: WorkspaceBulkClose,
    ) -> Result<WorkspaceOperation<WorkspaceCloseReport>, WorkspaceOwnerFault> {
        self.run(|owner| {
            let mut report = owner.bulk_close_model(action);
            if matches!(&report.outcome, WorkspaceCloseOutcome::BulkProcessed) {
                let unloaded_active = owner
                    .coordinator
                    .registry_for_owner()
                    .owner_active_record()
                    .and_then(|(path, host)| host.is_none().then(|| path.to_owned()));
                if let Some(path) = unloaded_active {
                    let selection = owner.coordinator.select_document(
                        &path,
                        SelectionIntent::Foreground,
                        owner.context.selection(),
                    );
                    report.reselected_active = Some(Box::new(selection));
                }
            }
            report
        })
    }

    fn bulk_close_model(&mut self, action: WorkspaceBulkClose) -> WorkspaceCloseReport {
        if let WorkspaceBulkClose::Others(index) = action
            && index >= self.coordinator.open_count()
        {
            return WorkspaceCloseReport::unchanged(WorkspaceCloseOutcome::InvalidOthersIndex);
        }
        self.coordinator.bulk_close_for_owner(action);
        self.context
            .groups
            .cleanup_empty_groups(self.coordinator.registry_for_owner());
        let unavailable = if matches!(action, WorkspaceBulkClose::Others(_)) {
            Vec::new()
        } else {
            vec![WorkspaceOwnerUnavailable::ClosedTabPreviews]
        };
        WorkspaceCloseReport {
            outcome: WorkspaceCloseOutcome::BulkProcessed,
            persistence: Some(self.save_owner()),
            unavailable,
            reselected_active: None,
        }
    }

    pub(super) fn save_owner(&mut self) -> Result<WorkspaceSaveReport, DocumentAdmissionError> {
        self.context.store.save(
            self.coordinator.registry_for_owner(),
            &self.context.groups,
            &mut self.context.documents,
            &self.context.workspace,
            &mut self.context.settings_save_error,
        )
    }
}
