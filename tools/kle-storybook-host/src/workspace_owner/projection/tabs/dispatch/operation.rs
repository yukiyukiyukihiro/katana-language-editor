use super::super::{WorkspaceTabOutcome, WorkspaceTabPort, WorkspaceTabRejection};
use crate::{WorkspaceAppOwner, WorkspaceBulkClose};
use katana_ui_core::egui::text_command_surface::TabStripProposalOperation;

pub(super) fn apply(
    port: &WorkspaceTabPort,
    owner: &mut WorkspaceAppOwner,
    operation: TabStripProposalOperation,
) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
    match operation {
        TabStripProposalOperation::SelectPrevious => port.navigate(owner, false),
        TabStripProposalOperation::SelectNext => port.navigate(owner, true),
        TabStripProposalOperation::RestoreClosed => port.restore(owner),
        TabStripProposalOperation::MoveTabToGroup { tab, group } => {
            port.move_to_group(owner, &tab, &group)
        }
        TabStripProposalOperation::RemoveFromGroup(tab) => port.remove_from_group(owner, &tab),
        TabStripProposalOperation::SelectTab(target) => port.select(owner, &target),
        TabStripProposalOperation::RequestClose(target) => port.close(owner, &target),
        TabStripProposalOperation::SetPinned { tab, pinned } => port.pin(owner, &tab, pinned),
        _ => apply_close_operation(port, owner, operation),
    }
}

fn apply_close_operation(
    port: &WorkspaceTabPort,
    owner: &mut WorkspaceAppOwner,
    operation: TabStripProposalOperation,
) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
    match operation {
        TabStripProposalOperation::CloseOthers(target) => {
            close_relative(port, owner, &target, WorkspaceBulkClose::Others)
        }
        TabStripProposalOperation::CloseToLeft(target) => {
            close_relative(port, owner, &target, WorkspaceBulkClose::Left)
        }
        TabStripProposalOperation::CloseToRight(target) => {
            close_relative(port, owner, &target, WorkspaceBulkClose::Right)
        }
        TabStripProposalOperation::CloseAll if !port.catalog.tabs.is_empty() => {
            WorkspaceTabPort::bulk(owner, WorkspaceBulkClose::All)
        }
        _ => apply_group_operation(port, owner, operation),
    }
}

fn apply_group_operation(
    port: &WorkspaceTabPort,
    owner: &mut WorkspaceAppOwner,
    operation: TabStripProposalOperation,
) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
    match operation {
        TabStripProposalOperation::CreateGroup(tab) => port.create_group(owner, &tab),
        TabStripProposalOperation::SetGroupCollapsed { group, collapsed } => {
            port.collapse(owner, &group, collapsed)
        }
        TabStripProposalOperation::Ungroup(group) => port.remove_group(owner, &group, false),
        TabStripProposalOperation::CloseGroup(group) => port.remove_group(owner, &group, true),
        TabStripProposalOperation::RecolorGroup { group, swatch } => {
            port.recolor_group(owner, &group, &swatch)
        }
        TabStripProposalOperation::RenameGroup { group, name } => {
            port.rename_group(owner, &group, &name)
        }
        _ => Err(WorkspaceTabRejection::OperationNotOffered),
    }
}

fn close_relative(
    port: &WorkspaceTabPort,
    owner: &mut WorkspaceAppOwner,
    target: &katana_ui_core::egui::text_command_surface::TabStripTabTarget,
    action: fn(usize) -> WorkspaceBulkClose,
) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
    let slot = port.slot(owner, target)?;
    WorkspaceTabPort::bulk(owner, action(slot))
}
