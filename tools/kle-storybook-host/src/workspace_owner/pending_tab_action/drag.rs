use super::{
    PendingTabAction, WorkspaceAppOwner, WorkspaceOwnerFault, WorkspaceTabOutcome,
    WorkspaceTabRejection,
};
use crate::{TabDragReorder, WorkspaceTabDragCheckpoint};
use uuid::Uuid;

#[derive(Clone)]
pub(in crate::workspace_owner) struct PendingReorder {
    pub checkpoint: WorkspaceTabDragCheckpoint,
    pub cut: Uuid,
    pub authorization: Uuid,
    pub root: Uuid,
    pub plan: TabDragReorder,
}

impl WorkspaceAppOwner {
    pub(in crate::workspace_owner) fn queue_tab_reorder(&mut self, pending: PendingReorder) {
        self.pending_tab_action
            .set(PendingTabAction::Reorder(Box::new(pending)));
    }
}

impl PendingReorder {
    pub(super) fn apply(
        self,
        owner: &mut WorkspaceAppOwner,
    ) -> Result<WorkspaceTabOutcome, WorkspaceOwnerFault> {
        let authorized = match self.is_current_and_authorized(owner) {
            Ok(authorized) => authorized,
            Err(error) => return Ok(WorkspaceTabOutcome::DeliveryFault(error)),
        };
        if !authorized {
            return Ok(WorkspaceTabOutcome::Rejected(
                WorkspaceTabRejection::OldProjection,
            ));
        }
        owner
            .apply_document_reorder(self.plan.from, self.plan.to, self.plan.new_group_id)
            .map(WorkspaceTabOutcome::ReorderReport)
    }

    fn is_current_and_authorized(
        &self,
        owner: &WorkspaceAppOwner,
    ) -> Result<bool, crate::WorkspaceProjectionError> {
        let current = owner
            .projection
            .retained_tabs
            .as_ref()
            .is_some_and(|session| session.has_identity(self.authorization));
        if owner.last_accepted_tab_drag_cut != Some(self.cut)
            || !current
            || self.plan.from != self.checkpoint.source_slot()
        {
            return Ok(false);
        }
        let matches = self.checkpoint.matches_owner(owner, self.root)?;
        let authorized = match owner.projection.retained_tabs.as_ref() {
            Some(session) => session.authorizes_action(owner, self.authorization)?,
            None => false,
        };
        Ok(matches && authorized)
    }
}
