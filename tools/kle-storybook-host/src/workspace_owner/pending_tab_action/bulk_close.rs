use super::{
    PendingTabAction, WorkspaceAppOwner, WorkspaceOwnerFault, WorkspaceTabOutcome,
    WorkspaceTabRejection,
};
use crate::WorkspaceBulkClose;

#[derive(Clone)]
pub(in crate::workspace_owner) struct PendingBulkClose {
    pub(super) action: WorkspaceBulkClose,
    pub(super) anchor: Option<uuid::Uuid>,
}

pub(super) fn queue(owner: &mut WorkspaceAppOwner, action: WorkspaceBulkClose) -> bool {
    let anchor = match action {
        WorkspaceBulkClose::All => None,
        WorkspaceBulkClose::Others(index)
        | WorkspaceBulkClose::Left(index)
        | WorkspaceBulkClose::Right(index) => {
            let Some((identity, _, _)) = owner
                .coordinator
                .registry_for_owner()
                .owner_tab_record(index)
            else {
                return false;
            };
            Some(identity)
        }
    };
    owner
        .pending_tab_action
        .set(PendingTabAction::BulkClose(PendingBulkClose {
            action,
            anchor,
        }));
    true
}

impl PendingBulkClose {
    pub(super) fn apply(
        self,
        owner: &mut WorkspaceAppOwner,
    ) -> Result<WorkspaceTabOutcome, WorkspaceOwnerFault> {
        let Some(action) = resolve_action(owner, self.action, self.anchor) else {
            return Ok(WorkspaceTabOutcome::Rejected(
                WorkspaceTabRejection::UnknownTarget,
            ));
        };
        owner
            .close_documents_bulk(action)
            .map(WorkspaceTabOutcome::Close)
    }
}

fn resolve_action(
    owner: &WorkspaceAppOwner,
    action: WorkspaceBulkClose,
    anchor: Option<uuid::Uuid>,
) -> Option<WorkspaceBulkClose> {
    match (action, anchor) {
        (WorkspaceBulkClose::All, None) => Some(WorkspaceBulkClose::All),
        (WorkspaceBulkClose::Others(_), Some(id)) => owner
            .resolve_record_slot(id)
            .map(WorkspaceBulkClose::Others),
        (WorkspaceBulkClose::Left(_), Some(id)) => {
            owner.resolve_record_slot(id).map(WorkspaceBulkClose::Left)
        }
        (WorkspaceBulkClose::Right(_), Some(id)) => {
            owner.resolve_record_slot(id).map(WorkspaceBulkClose::Right)
        }
        _ => None,
    }
}
