use super::{WorkspaceAppOwner, WorkspaceOwnerFault, WorkspaceTabOutcome, WorkspaceTabRejection};

impl WorkspaceAppOwner {
    pub(super) fn apply_pending_close(
        &mut self,
        identity: uuid::Uuid,
    ) -> Result<WorkspaceTabOutcome, WorkspaceOwnerFault> {
        let Some(index) = self.resolve_record_slot(identity) else {
            return Ok(WorkspaceTabOutcome::Rejected(
                WorkspaceTabRejection::UnknownTarget,
            ));
        };
        self.close_from_tab(index).map(WorkspaceTabOutcome::Close)
    }
}
