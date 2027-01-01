use super::{WorkspaceTabOutcome, WorkspaceTabPort, WorkspaceTabRejection};
use crate::{GroupLifecycleAction, WorkspaceAppOwner, WorkspaceBulkClose};
use katana_ui_core::egui::text_command_surface::{TabStripProposalOperation, TabStripTabTarget};

mod operation;

impl WorkspaceTabPort {
    pub(super) fn dispatch(
        &self,
        owner: &mut WorkspaceAppOwner,
        operation: TabStripProposalOperation,
    ) -> WorkspaceTabOutcome {
        match self.apply_operation(owner, operation) {
            Ok(outcome) => outcome,
            Err(error) => WorkspaceTabOutcome::Rejected(error),
        }
    }

    fn apply_operation(
        &self,
        owner: &mut WorkspaceAppOwner,
        operation: TabStripProposalOperation,
    ) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
        operation::apply(self, owner, operation)
    }

    pub(super) fn slot(
        &self,
        owner: &WorkspaceAppOwner,
        target: &TabStripTabTarget,
    ) -> Result<usize, WorkspaceTabRejection> {
        self.catalog
            .resolve_tab(owner, target)
            .ok_or(WorkspaceTabRejection::UnknownTarget)
    }

    fn select(
        &self,
        owner: &mut WorkspaceAppOwner,
        target: &TabStripTabTarget,
    ) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
        let slot = self.slot(owner, target)?;
        if self
            .catalog
            .tabs
            .iter()
            .any(|tab| &tab.target == target && tab.active)
        {
            return Err(WorkspaceTabRejection::OperationNotOffered);
        }
        let path = owner
            .coordinator
            .registry_for_owner()
            .owner_tab_record(slot)
            .map(|(_, path, _)| path.to_owned())
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        owner.queue_tab_selection(path.clone());
        Ok(WorkspaceTabOutcome::SelectionQueued(path))
    }

    fn close(
        &self,
        owner: &mut WorkspaceAppOwner,
        target: &TabStripTabTarget,
    ) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
        let slot = self.slot(owner, target)?;
        owner
            .coordinator
            .registry_for_owner()
            .owner_tab_dirty(slot)
            .map_err(|_| WorkspaceTabRejection::HostBorrow)?
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        if !owner.queue_tab_close(slot) {
            return Err(WorkspaceTabRejection::UnknownTarget);
        }
        let identity = owner
            .pending_tab_close_identity()
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        Ok(WorkspaceTabOutcome::CloseQueued(identity))
    }

    fn pin(
        &self,
        owner: &mut WorkspaceAppOwner,
        target: &TabStripTabTarget,
        pinned: bool,
    ) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
        let slot = self.slot(owner, target)?;
        if self
            .catalog
            .tabs
            .iter()
            .any(|tab| &tab.target == target && (tab.virtual_path || tab.pinned == pinned))
        {
            return Err(WorkspaceTabRejection::OperationNotOffered);
        }
        let current = owner
            .coordinator
            .registry_for_owner()
            .is_pinned(slot)
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        if current == pinned {
            return Ok(WorkspaceTabOutcome::Unchanged);
        }
        if !owner.queue_tab_pin(slot) {
            return Err(WorkspaceTabRejection::UnknownTarget);
        }
        Ok(WorkspaceTabOutcome::PinQueued(slot))
    }

    fn collapse(
        &self,
        owner: &mut WorkspaceAppOwner,
        target: &katana_ui_core::egui::text_command_surface::TabStripGroupTarget,
        collapsed: bool,
    ) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
        let id = self
            .catalog
            .resolve_group(owner, target)
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        if self.group_collapse_matches_projection(target, collapsed) {
            return Err(WorkspaceTabRejection::OperationNotOffered);
        }
        let current = owner
            .context
            .groups
            .groups()
            .iter()
            .find(|group| group.id == id)
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        if current.collapsed == collapsed {
            return Ok(WorkspaceTabOutcome::Unchanged);
        }
        let id = id.to_owned();
        owner.queue_group_collapse(id.clone());
        Ok(WorkspaceTabOutcome::GroupQueued(
            GroupLifecycleAction::ToggleCollapse { id },
        ))
    }

    fn group_collapse_matches_projection(
        &self,
        target: &katana_ui_core::egui::text_command_surface::TabStripGroupTarget,
        collapsed: bool,
    ) -> bool {
        self.catalog
            .groups
            .iter()
            .any(|group| &group.target == target && group.collapsed == collapsed)
    }

    fn bulk(
        owner: &mut WorkspaceAppOwner,
        action: WorkspaceBulkClose,
    ) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
        if !owner.queue_tab_bulk_close(action) {
            return Err(WorkspaceTabRejection::UnknownTarget);
        }
        Ok(WorkspaceTabOutcome::BulkCloseQueued(action))
    }
}
