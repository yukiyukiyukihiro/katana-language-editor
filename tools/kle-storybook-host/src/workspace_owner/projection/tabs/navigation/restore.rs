use super::super::{WorkspaceTabOutcome, WorkspaceTabPort, WorkspaceTabRejection};
use crate::WorkspaceAppOwner;

impl WorkspaceTabPort {
    pub(in crate::workspace_owner::projection::tabs) fn restore(
        &self,
        owner: &mut WorkspaceAppOwner,
    ) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
        if !self.catalog.restore_offered {
            return Err(WorkspaceTabRejection::OperationNotOffered);
        }
        owner.queue_tab_restore();
        Ok(WorkspaceTabOutcome::RestoreQueued)
    }
}
