use super::{
    Case, Kind, TestResult, apply_external_recolor, apply_fresh, assert_fresh_session,
    assert_old_projection_logged, capture, capture_fresh_transport, issue_fresh,
};
use crate::WorkspaceLeaseProvider;
use crate::workspace_owner::pending_tab_action::{PendingTabAction, TabActionPhase};
use katana_ui_core::egui::text_command_surface::{
    TabStripProposal, TabStripProposalOrigin, TabStripProposalPortError,
};
use std::rc::Rc;

#[test]
fn late_old_port_preserves_already_queued_fresh_action() -> TestResult {
    for old in kinds() {
        for fresh in kinds() {
            verify_delivery(old, fresh)?;
        }
    }
    Ok(())
}

fn kinds() -> [Kind; 4] {
    [Kind::Rename, Kind::Recolor, Kind::Ungroup, Kind::Close]
}

fn verify_delivery(old_kind: Kind, fresh_kind: Kind) -> TestResult {
    let mut case = Case::new()?;
    let mut old_port = case.port.clone();
    let proposal = TabStripProposal::new(2, case.correlation.clone(), case.operation(old_kind))
        .with_origin(TabStripProposalOrigin::GroupPopup);
    apply_external_recolor(&mut case)?;
    let fresh = issue_fresh(&mut case)?;
    capture_fresh_transport(&mut case, &fresh)?;
    case.forward(3, case.operation(fresh_kind))
        .map_err(|error| format!("fresh delivery: {error:?}"))?;
    let pending = pending_group(&case)?;
    let before = capture(&case)?;
    let log = WorkspaceLeaseProvider::new(Rc::clone(&case.owner)).tab_effect_log()?;
    log.drain();
    assert_eq!(
        old_port.forward_once(proposal),
        Err(TabStripProposalPortError::Rejected)
    );
    assert!(pending_group(&case)? == pending);
    assert_eq!(capture(&case)?, before);
    assert_old_projection_logged(&log);
    assert_fresh_session(&case, &fresh);
    apply_fresh(&mut case, fresh_kind)
}

fn pending_group(
    case: &Case,
) -> TestResult<(crate::GroupPopupActionSelection, Option<TabActionPhase>)> {
    let owner = case.owner.borrow();
    let PendingTabAction::Group(selection) = &owner.pending_tab_action.action else {
        return Err("fresh group selection missing".into());
    };
    Ok((selection.clone(), owner.pending_tab_action.phase))
}
