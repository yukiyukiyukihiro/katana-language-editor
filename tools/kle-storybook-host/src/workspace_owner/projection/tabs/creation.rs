use super::{WorkspaceTabOutcome, WorkspaceTabPort, WorkspaceTabRejection};
use crate::WorkspaceAppOwner;
use katana_ui_core::egui::text_command_surface::TabStripTabTarget;

impl WorkspaceTabPort {
    pub(super) fn create_group(
        &self,
        owner: &mut WorkspaceAppOwner,
        target: &TabStripTabTarget,
    ) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
        let (identity, path) = self.membership_record(owner, target)?;
        owner.queue_tab_group_creation_admitted(identity, path.clone());
        Ok(WorkspaceTabOutcome::CreationQueued(path))
    }
}
