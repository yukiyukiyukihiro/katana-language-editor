use super::{GroupLifecycleAction, WorkspaceAppOwner, WorkspaceOperation, WorkspaceOwnerFault};
use crate::GroupPopupApplyError;
use crate::{DocumentAdmissionError, WorkspaceSaveReport};

type GroupMutationResult = Result<
    WorkspaceOperation<Result<WorkspaceSaveReport, DocumentAdmissionError>>,
    GroupPopupApplyError,
>;

impl WorkspaceAppOwner {
    pub(in crate::workspace_owner) fn apply_queued_group_lifecycle(
        &mut self,
        action: GroupLifecycleAction,
        authorization: Option<uuid::Uuid>,
    ) -> GroupMutationResult {
        if let Some(token) = authorization
            && !self.checked_queued_group_authorization(token)?
        {
            self.reject_queued_group_action(token);
            return Err(GroupPopupApplyError::ProjectionChanged);
        }
        match authorization {
            None => self.apply_group_lifecycle(action).map_err(Into::into),
            Some(_)
                if matches!(
                    action,
                    GroupLifecycleAction::Rename { .. } | GroupLifecycleAction::Recolor { .. }
                ) =>
            {
                self.run_queued_attribute(action)
            }
            Some(_) => self.apply_group_lifecycle(action).map_err(Into::into),
        }
    }

    fn reject_queued_group_action(&mut self, token: uuid::Uuid) {
        if let Some(session) = self.projection.retained_tabs.as_ref() {
            session.reject_queued_authority(token);
        }
    }

    fn run_queued_attribute(&mut self, action: GroupLifecycleAction) -> GroupMutationResult {
        let session = self
            .projection
            .retained_tabs
            .as_ref()
            .cloned()
            .ok_or(WorkspaceOwnerFault::TabProjectionChanged)?;
        let result = self.run_bound(|owner| {
            owner
                .coordinator
                .apply_group_lifecycle(action.clone(), owner.context.lifecycle())
        });
        let applied = result
            .as_ref()
            .is_ok_and(|operation| operation.binding_epoch.is_ok());
        session.finish_attribute(self, &action, applied);
        result.map_err(Into::into)
    }
}
