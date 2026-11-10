use super::{
    GroupPopupActionSelection, WorkspaceAppOwner, WorkspaceOwnerFault, WorkspaceTabOutcome,
    WorkspaceTabRejection,
};
use crate::GroupPopupApplyError;

impl WorkspaceAppOwner {
    pub(super) fn apply_pending_group(
        &mut self,
        selection: GroupPopupActionSelection,
    ) -> Result<Option<WorkspaceTabOutcome>, WorkspaceOwnerFault> {
        match self.apply_selected_group_popup_action(selection) {
            Ok(operation) => Ok(operation.map(WorkspaceTabOutcome::Group)),
            Err(GroupPopupApplyError::ProjectionChanged) => Ok(Some(
                WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::QueuedGroupProjectionChanged),
            )),
            Err(GroupPopupApplyError::Owner(fault)) => Err(fault),
            Err(GroupPopupApplyError::Catalog(error)) => {
                Ok(Some(WorkspaceTabOutcome::GroupAuthorizationFault(error)))
            }
        }
    }
}
