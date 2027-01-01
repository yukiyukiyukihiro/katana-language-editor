use super::{
    GroupPopupActionSelection, WorkspaceAppOwner, WorkspaceOwnerFault, WorkspaceTabOutcome,
    WorkspaceTabRejection,
};
use crate::SelectionIntent;
use std::path::{Path, PathBuf};

#[cfg(test)]
mod workspace_owner_regressions;

mod group;
mod membership;
use membership::PendingMembership;
mod bulk_close;
mod close;
mod creation;
mod directory_group;
mod drag;
pub(in crate::workspace_owner) use drag::PendingReorder;
#[derive(Clone, Default)]
pub(super) enum PendingTabAction {
    #[default]
    None,
    Group(GroupPopupActionSelection),
    SelectDocument(PathBuf),
    TogglePin(PendingPin),
    CloseDocument(uuid::Uuid),
    BulkClose(bulk_close::PendingBulkClose),
    RestoreClosed,
    CreateGroup {
        identity: Option<uuid::Uuid>,
        path: PathBuf,
    },
    Membership(PendingMembership),
    DirectoryGroup(directory_group::PendingDirectoryGroup),
    Reorder(Box<PendingReorder>),
}
#[derive(Clone)]
pub(super) struct PendingPin {
    slot: usize,
    identity: uuid::Uuid,
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum TabActionPhase {
    Strip,
    Navigation,
    Drag,
    TrailingClose,
}
#[derive(Clone, Default)]
pub(super) struct PendingTabActionSlot {
    pub(super) action: PendingTabAction,
    pub(super) phase: Option<TabActionPhase>,
}

impl PendingTabActionSlot {
    pub(super) fn set(&mut self, action: PendingTabAction) {
        self.action = action;
        self.phase = None;
    }
}

impl WorkspaceAppOwner {
    /// 受理済みのraw pathだけを保持し、選択や保存は次のUI更新で行う。
    pub fn queue_tab_selection(&mut self, path: PathBuf) {
        self.pending_tab_action
            .set(PendingTabAction::SelectDocument(path));
    }

    pub fn pending_tab_selection(&self) -> Option<&Path> {
        match &self.pending_tab_action.action {
            PendingTabAction::SelectDocument(path) => Some(path),
            _ => None,
        }
    }

    pub fn queue_tab_pin(&mut self, index: usize) -> bool {
        let Some((identity, _, _)) = self
            .coordinator
            .registry_for_owner()
            .owner_tab_record(index)
        else {
            return false;
        };
        self.pending_tab_action
            .set(PendingTabAction::TogglePin(PendingPin {
                slot: index,
                identity,
            }));
        true
    }

    pub fn pending_tab_pin(&self) -> Option<usize> {
        match &self.pending_tab_action.action {
            PendingTabAction::TogglePin(pin) => Some(pin.slot),
            _ => None,
        }
    }

    pub fn pending_tab_pin_identity(&self) -> Option<uuid::Uuid> {
        match &self.pending_tab_action.action {
            PendingTabAction::TogglePin(pin) => Some(pin.identity),
            _ => None,
        }
    }

    pub fn queue_tab_close(&mut self, index: usize) -> bool {
        let Some((identity, _, _)) = self
            .coordinator
            .registry_for_owner()
            .owner_tab_record(index)
        else {
            return false;
        };
        self.pending_tab_action
            .set(PendingTabAction::CloseDocument(identity));
        true
    }

    pub fn pending_tab_close_identity(&self) -> Option<uuid::Uuid> {
        match &self.pending_tab_action.action {
            PendingTabAction::CloseDocument(identity) => Some(*identity),
            _ => None,
        }
    }

    pub fn queue_tab_bulk_close(&mut self, action: crate::WorkspaceBulkClose) -> bool {
        bulk_close::queue(self, action)
    }

    pub fn pending_tab_bulk_close(
        &self,
    ) -> Option<(crate::WorkspaceBulkClose, Option<uuid::Uuid>)> {
        match &self.pending_tab_action.action {
            PendingTabAction::BulkClose(pending) => Some((pending.action, pending.anchor)),
            _ => None,
        }
    }

    pub fn queue_tab_restore(&mut self) {
        self.pending_tab_action.set(PendingTabAction::RestoreClosed);
    }

    pub fn pending_tab_restore(&self) -> bool {
        matches!(
            self.pending_tab_action.action,
            PendingTabAction::RestoreClosed
        )
    }

    pub(super) fn apply_pending_tab_action(
        &mut self,
    ) -> Result<Option<WorkspaceTabOutcome>, WorkspaceOwnerFault> {
        match std::mem::take(&mut self.pending_tab_action).action {
            PendingTabAction::None => Ok(None),
            PendingTabAction::Group(selection) => self.apply_pending_group(selection),
            PendingTabAction::SelectDocument(path) => self
                .select_document(&path, SelectionIntent::Foreground)
                .map(|operation| Some(WorkspaceTabOutcome::Selection(operation))),
            PendingTabAction::TogglePin(pin) => self.apply_pending_pin(pin).map(Some),
            PendingTabAction::CloseDocument(identity) => {
                self.apply_pending_close(identity).map(Some)
            }
            PendingTabAction::BulkClose(action) => action.apply(self).map(Some),
            PendingTabAction::RestoreClosed => self
                .restore_closed_document()
                .map(|operation| Some(WorkspaceTabOutcome::Restore(operation))),
            PendingTabAction::CreateGroup { identity, path } => {
                self.apply_pending_creation(identity, path).map(Some)
            }
            PendingTabAction::Membership(action) => self.apply_pending_membership(action).map(Some),
            PendingTabAction::DirectoryGroup(action) => action.apply(self).map(Some),
            PendingTabAction::Reorder(action) => (*action).apply(self).map(Some),
        }
    }

    fn apply_pending_pin(
        &mut self,
        pin: PendingPin,
    ) -> Result<WorkspaceTabOutcome, WorkspaceOwnerFault> {
        let Some(index) = self.resolve_record_slot(pin.identity) else {
            return Ok(WorkspaceTabOutcome::Rejected(
                WorkspaceTabRejection::UnknownTarget,
            ));
        };
        self.toggle_pin(index).map(WorkspaceTabOutcome::Pin)
    }

    pub(super) fn resolve_record_slot(&self, identity: uuid::Uuid) -> Option<usize> {
        let registry = self.coordinator.registry_for_owner();
        (0..registry.open_count()).find(|&index| {
            registry
                .owner_tab_record(index)
                .is_some_and(|(current, _, _)| current == identity)
        })
    }
}
