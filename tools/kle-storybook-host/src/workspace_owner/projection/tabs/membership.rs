use super::catalog::{GroupRow, TabRow};
use super::{WorkspaceTabOutcome, WorkspaceTabPort, WorkspaceTabRejection};
use crate::WorkspaceAppOwner;
use katana_ui_core::egui::text_command_surface::{TabStripGroupTarget, TabStripTabTarget};
use std::path::{Path, PathBuf};
use uuid::Uuid;

impl GroupRow {
    pub(super) fn contains(&self, path: &Path) -> bool {
        let raw = path.to_string_lossy();
        self.member_paths
            .iter()
            .any(|member| member == raw.as_ref())
    }

    pub(super) fn accepts(&self, tab: &TabRow) -> bool {
        self.id != "demo" && !self.contains(&tab.path)
    }
}

impl TabRow {
    pub(super) fn drag_source_allowed(&self) -> bool {
        !self.path.to_string_lossy().starts_with("Katana://Demo/")
    }

    pub(super) fn groupable(&self) -> bool {
        !self.virtual_path && !self.pinned
    }
}

impl WorkspaceTabPort {
    pub(super) fn membership_record(
        &self,
        owner: &WorkspaceAppOwner,
        target: &TabStripTabTarget,
    ) -> Result<(Uuid, PathBuf), WorkspaceTabRejection> {
        let slot = self.slot(owner, target)?;
        let offered = self
            .catalog
            .tabs
            .iter()
            .find(|tab| &tab.target == target)
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        self.validate_membership_tab(owner, slot, offered)
    }

    fn validate_membership_tab(
        &self,
        owner: &WorkspaceAppOwner,
        slot: usize,
        offered: &TabRow,
    ) -> Result<(Uuid, PathBuf), WorkspaceTabRejection> {
        let (identity, path, pinned) = owner
            .coordinator
            .registry_for_owner()
            .owner_tab_record(slot)
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        if !offered.groupable() || pinned || path.to_string_lossy().starts_with("Katana://") {
            return Err(WorkspaceTabRejection::OperationNotOffered);
        }
        Ok((identity, path.to_owned()))
    }

    pub(super) fn move_to_group(
        &self,
        owner: &mut WorkspaceAppOwner,
        tab: &TabStripTabTarget,
        target: &TabStripGroupTarget,
    ) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
        let (identity, path) = self.membership_record(owner, tab)?;
        let id = self.resolve_add_group(owner, target, &path)?;
        owner.queue_tab_group_add_admitted(id.to_owned(), identity, path.clone());
        Ok(WorkspaceTabOutcome::MembershipQueued {
            group: id.to_owned(),
            path,
        })
    }

    fn resolve_add_group<'a>(
        &'a self,
        owner: &WorkspaceAppOwner,
        target: &TabStripGroupTarget,
        path: &Path,
    ) -> Result<&'a str, WorkspaceTabRejection> {
        let id = self
            .catalog
            .resolve_group(owner, target)
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        self.validate_add_membership(owner, target, id, path)?;
        Ok(id)
    }

    fn validate_add_membership(
        &self,
        owner: &WorkspaceAppOwner,
        target: &TabStripGroupTarget,
        id: &str,
        path: &Path,
    ) -> Result<(), WorkspaceTabRejection> {
        let offered = self
            .catalog
            .groups
            .iter()
            .find(|group| &group.target == target)
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        let current = owner
            .context
            .groups
            .groups()
            .iter()
            .find(|group| group.id == id)
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        let raw = path.to_string_lossy();
        if offered.id == "demo"
            || offered.contains(path)
            || current.is_demo()
            || current.members.iter().any(|member| member == raw.as_ref())
        {
            return Err(WorkspaceTabRejection::OperationNotOffered);
        }
        Ok(())
    }

    pub(super) fn remove_from_group(
        &self,
        owner: &mut WorkspaceAppOwner,
        tab: &TabStripTabTarget,
    ) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
        let (identity, path) = self.membership_record(owner, tab)?;
        if !self.membership_is_current(owner, &path) {
            return Err(WorkspaceTabRejection::OperationNotOffered);
        }
        owner.queue_tab_group_removal_admitted(identity, path.clone());
        Ok(WorkspaceTabOutcome::MembershipRemovalQueued(path))
    }

    fn membership_is_current(&self, owner: &WorkspaceAppOwner, path: &Path) -> bool {
        let raw = path.to_string_lossy();
        let offered = self.catalog.groups.iter().any(|group| group.contains(path));
        let current = owner
            .context
            .groups
            .groups()
            .iter()
            .any(|group| group.members.iter().any(|member| member == raw.as_ref()));
        offered && current
    }
}
