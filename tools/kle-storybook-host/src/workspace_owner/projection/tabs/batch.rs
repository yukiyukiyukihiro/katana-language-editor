use super::{WorkspaceTabOutcome, WorkspaceTabPort, WorkspaceTabRejection as Rejection};
use katana_ui_core::egui::text_command_surface::{
    TabStripProposal, TabStripProposalOperation as Operation, TabStripProposalOrigin as Origin,
    TabStripProposalPortError,
};

pub(super) fn forward(
    port: &mut WorkspaceTabPort,
    proposals: Vec<TabStripProposal>,
) -> Result<(), TabStripProposalPortError> {
    let operation = select(port, proposals).map_err(|reason| {
        port.outcomes.record(WorkspaceTabOutcome::Rejected(reason));
        TabStripProposalPortError::Rejected
    })?;
    port.forward_operation(
        port.catalog.correlation.clone(),
        Some(Origin::GroupPopup),
        operation,
    )
}

/* WHY: 確定した同一フレームでは色選択が改名より後。途中候補を予約すると古い改名が残る。 */
fn select(
    port: &WorkspaceTabPort,
    proposals: Vec<TabStripProposal>,
) -> Result<Operation, Rejection> {
    let owner = port.owner.upgrade().ok_or(Rejection::OwnerDropped)?;
    let owner = owner.try_borrow().map_err(|_| Rejection::OwnerBorrow)?;
    let mut target = None;
    let mut selected = None;
    for proposal in proposals {
        let operation = offered_operation(port, proposal)?;
        match &operation {
            Operation::RenameGroup { group, name } if selected.is_none() => {
                port.rename_candidate(&owner, group, name)?;
                if target
                    .replace(group.clone())
                    .is_some_and(|old| old != *group)
                {
                    return Err(Rejection::UnknownTarget);
                }
            }
            Operation::RecolorGroup { group, swatch } if target.as_ref() == Some(group) => {
                port.recolor_candidate(&owner, group, swatch)?;
                selected = Some(operation);
            }
            _ => return Err(Rejection::OperationNotOffered),
        }
    }
    selected.ok_or(Rejection::OperationNotOffered)
}

fn offered_operation(
    port: &WorkspaceTabPort,
    proposal: TabStripProposal,
) -> Result<Operation, Rejection> {
    if proposal.correlation() != port.catalog.correlation {
        return Err(Rejection::WrongCorrelation);
    }
    if proposal.origin() != Some(Origin::GroupPopup) {
        return Err(Rejection::OperationNotOffered);
    }
    Ok(proposal.into_operation())
}
