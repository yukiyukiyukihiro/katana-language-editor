use super::{CatalogSemanticKey, RetainedTabSession};
use crate::{GroupLifecycleAction, WorkspaceAppOwner};

impl RetainedTabSession {
    pub(in crate::workspace_owner) fn has_identity(&self, identity: uuid::Uuid) -> bool {
        self.identity == identity
    }

    pub(in crate::workspace_owner) fn authorizes_action(
        &self,
        owner: &WorkspaceAppOwner,
        authorization: uuid::Uuid,
    ) -> Result<bool, crate::WorkspaceProjectionError> {
        self.checked_matches_owner(owner)
            .map(|current| self.has_identity(authorization) && current)
    }

    pub(in crate::workspace_owner) fn finish_attribute(
        &self,
        owner: &WorkspaceAppOwner,
        action: &GroupLifecycleAction,
        applied: bool,
    ) {
        let expected = self.expected.take();
        let updated = expected.and_then(|mut key| {
            let patched = patch_attribute(&mut key, action);
            (applied && self.active.get() && patched).then_some(key)
        });
        self.expected.set(updated);
        if !applied {
            self.invalidate();
            return;
        }
        let valid = self.record_owner_validation(owner);
        if !valid {
            self.invalidate();
        }
    }

    pub(in crate::workspace_owner) fn reconcile_after_operation(
        &self,
        owner: &mut WorkspaceAppOwner,
    ) {
        if self.record_owner_validation(owner) {
            return;
        }
        self.invalidate();
        if owner
            .projection
            .retained_tabs
            .as_ref()
            .is_some_and(|session| session.has_identity(self.identity))
        {
            owner.projection.invalidate_retained_tabs();
        }
    }

    fn record_owner_validation(&self, owner: &WorkspaceAppOwner) -> bool {
        match self.checked_matches_owner(owner) {
            Ok(current) => current,
            Err(error) => {
                self.outcomes
                    .record(crate::WorkspaceTabOutcome::DeliveryFault(error));
                false
            }
        }
    }

    pub(in crate::workspace_owner::projection::tabs) fn authorize_queued_group(
        &self,
        owner: &mut WorkspaceAppOwner,
        action: &GroupLifecycleAction,
        correlation: &katana_ui_core::egui::text_command_surface::TabStripCorrelation,
    ) {
        if self.active.get() && *correlation == self.correlation {
            owner.authorize_pending_group_action(action, self.identity);
        }
    }
}

fn patch_attribute(key: &mut CatalogSemanticKey, action: &GroupLifecycleAction) -> bool {
    match action {
        GroupLifecycleAction::Rename { id, name } => key.rename_group(id, name),
        GroupLifecycleAction::Recolor { id, color_hex } => {
            if let Some(group) = key.groups.iter_mut().find(|group| group.id == *id) {
                group.color_hex.clone_from(color_hex);
                true
            } else {
                false
            }
        }
        _ => false,
    }
}
