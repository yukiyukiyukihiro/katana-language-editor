use super::WorkspaceReportReceipt;
use crate::{
    WorkspaceBulkClose, WorkspaceCloseOutcome, WorkspaceCloseReport, WorkspaceOperation,
    WorkspaceTabOutcome,
};

impl WorkspaceReportReceipt {
    pub fn queued_bulk_close_scope(&self) -> Option<WorkspaceBulkClose> {
        match &self.outcome {
            WorkspaceTabOutcome::BulkCloseQueued(scope) => Some(*scope),
            _ => None,
        }
    }

    pub fn bulk_close_outcome(&self) -> Option<&WorkspaceOperation<WorkspaceCloseReport>> {
        let WorkspaceTabOutcome::Close(operation) = &self.outcome else {
            return None;
        };
        (operation.outcome.outcome == WorkspaceCloseOutcome::BulkProcessed).then_some(operation)
    }
}
