use super::{WorkspaceAppOwner, WorkspaceTabOutcome};
use crate::workspace_owner::pending_tab_action::{PendingTabActionSlot, TabActionPhase};
use katana_ui_core::egui::text_command_surface::{
    TabStripProposalOperation as Operation, TabStripProposalOrigin as Origin,
};

pub(super) fn phase(operation: &Operation, origin: Option<Origin>) -> TabActionPhase {
    match (operation, origin) {
        (Operation::SelectPrevious | Operation::SelectNext, Some(Origin::Navigation)) => {
            TabActionPhase::Navigation
        }
        (Operation::RequestClose(_), Some(Origin::TrailingControl)) => {
            TabActionPhase::TrailingClose
        }
        (
            Operation::ReorderTab { .. }
            | Operation::ReorderGroup { .. }
            | Operation::FinishDrag { .. },
            Some(Origin::DragTerminal),
        ) => TabActionPhase::Drag,
        _ => TabActionPhase::Strip,
    }
}

pub(super) fn resolve(
    owner: &mut WorkspaceAppOwner,
    old: PendingTabActionSlot,
    phase: TabActionPhase,
    outcome: WorkspaceTabOutcome,
) -> WorkspaceTabOutcome {
    if !queued(&outcome) {
        owner.pending_tab_action = old;
        return outcome;
    }
    if old.phase.is_some_and(|previous| previous > phase) {
        owner.pending_tab_action = old;
        return WorkspaceTabOutcome::Unchanged;
    }
    owner.pending_tab_action.phase = Some(phase);
    outcome
}

fn queued(outcome: &WorkspaceTabOutcome) -> bool {
    matches!(
        outcome,
        WorkspaceTabOutcome::SelectionQueued(_)
            | WorkspaceTabOutcome::PinQueued(_)
            | WorkspaceTabOutcome::CloseQueued(_)
            | WorkspaceTabOutcome::BulkCloseQueued(_)
            | WorkspaceTabOutcome::RestoreQueued
            | WorkspaceTabOutcome::CreationQueued(_)
            | WorkspaceTabOutcome::MembershipQueued { .. }
            | WorkspaceTabOutcome::MembershipRemovalQueued(_)
            | WorkspaceTabOutcome::GroupQueued(_)
            | WorkspaceTabOutcome::ReorderQueued
    )
}
