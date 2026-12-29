use super::{WorkspaceTabOutcome, WorkspaceTabPort, WorkspaceTabRejection};
use crate::{GroupLifecycleAction, WorkspaceAppOwner};
use katana_ui_core::egui::text_command_surface::{
    TabStripGroupTarget, TabStripSwatchTarget, TabStripText,
};

impl WorkspaceTabPort {
    pub(super) fn rename_group(
        &self,
        owner: &mut WorkspaceAppOwner,
        target: &TabStripGroupTarget,
        name: &TabStripText,
    ) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
        let Some(action) = self.rename_candidate(owner, target, name)? else {
            return Ok(WorkspaceTabOutcome::Unchanged);
        };
        Ok(queue_popup_action(owner, action))
    }

    pub(super) fn rename_candidate(
        &self,
        owner: &WorkspaceAppOwner,
        target: &TabStripGroupTarget,
        name: &TabStripText,
    ) -> Result<Option<GroupLifecycleAction>, WorkspaceTabRejection> {
        let id = self
            .catalog
            .resolve_group(owner, target)
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        self.require_rename_offered(target)?;
        let current = owner
            .context
            .groups
            .groups()
            .iter()
            .find(|group| group.id == id)
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        Ok(
            (current.name != name.as_str()).then(|| GroupLifecycleAction::Rename {
                id: id.to_owned(),
                name: name.as_str().to_owned(),
            }),
        )
    }

    fn require_rename_offered(
        &self,
        target: &TabStripGroupTarget,
    ) -> Result<(), WorkspaceTabRejection> {
        let offered = self
            .catalog
            .groups
            .iter()
            .find(|group| &group.target == target)
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        if !offered.rename_offered {
            return Err(WorkspaceTabRejection::OperationNotOffered);
        }
        Ok(())
    }

    fn live_group<'a>(
        &'a self,
        owner: &WorkspaceAppOwner,
        target: &TabStripGroupTarget,
    ) -> Result<&'a str, WorkspaceTabRejection> {
        self.catalog
            .resolve_group(owner, target)
            .ok_or(WorkspaceTabRejection::UnknownTarget)
    }

    pub(super) fn remove_group(
        &self,
        owner: &mut WorkspaceAppOwner,
        target: &TabStripGroupTarget,
        close_documents: bool,
    ) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
        let id = self.live_group(owner, target)?.to_owned();
        let action = if close_documents {
            GroupLifecycleAction::Close { id }
        } else {
            GroupLifecycleAction::Ungroup { id }
        };
        Ok(queue_popup_action(owner, action))
    }

    pub(super) fn recolor_group(
        &self,
        owner: &mut WorkspaceAppOwner,
        target: &TabStripGroupTarget,
        swatch: &TabStripSwatchTarget,
    ) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
        let Some(action) = self.recolor_candidate(owner, target, swatch)? else {
            return Ok(WorkspaceTabOutcome::Unchanged);
        };
        Ok(queue_popup_action(owner, action))
    }

    pub(super) fn recolor_candidate(
        &self,
        owner: &WorkspaceAppOwner,
        target: &TabStripGroupTarget,
        swatch: &TabStripSwatchTarget,
    ) -> Result<Option<GroupLifecycleAction>, WorkspaceTabRejection> {
        let id = self.live_group(owner, target)?;
        let choice = self
            .catalog
            .colors
            .iter()
            .find(|choice| &choice.target == swatch)
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        let current = owner
            .context
            .groups
            .groups()
            .iter()
            .find(|group| group.id == id)
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        if current.color_hex == choice.hex {
            return Ok(None);
        }
        Ok(Some(GroupLifecycleAction::Recolor {
            id: id.to_owned(),
            color_hex: choice.hex.to_owned(),
        }))
    }
}

fn queue_popup_action(
    owner: &mut WorkspaceAppOwner,
    action: GroupLifecycleAction,
) -> WorkspaceTabOutcome {
    let candidate = action.clone();
    match owner.queue_group_popup_action(action) {
        Ok(()) if owner.pending_group_popup_action() == Some(&candidate) => {
            WorkspaceTabOutcome::GroupQueued(candidate)
        }
        Ok(()) => WorkspaceTabOutcome::Unchanged,
        Err(error) => WorkspaceTabOutcome::GroupQueueRejected(error),
    }
}
