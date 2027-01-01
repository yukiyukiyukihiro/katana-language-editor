mod availability;
mod display_carry;
mod invalid_catalog;
mod lifecycle;
mod origin;
mod persistence;
mod phase_roundtrip;
mod placements;
mod relay;
mod replay;
mod selection;
mod support;
use crate::WorkspaceTabOutcome;
use katana_ui_core::egui::text_command_surface::{TabStripProposalPortError, TabStripTabPlacement};
use support::{Case, TestResult};

const INVALID_PLACEMENT_START_NONCE: u64 = 3;

#[test]
fn start_reprojection_finish_and_apply_once() -> TestResult {
    let mut case = Case::new()?;
    let mut first = case.issue()?;
    first.start(1)?;
    let _second = case.issue()?;
    first.finish(2, Some(TabStripTabPlacement::EndOfStrip))?;
    assert!(matches!(
        case.last(),
        Some(WorkspaceTabOutcome::ReorderQueued)
    ));
    assert_eq!(
        first.finish_result(3, Some(TabStripTabPlacement::EndOfStrip)),
        Err(TabStripProposalPortError::Rejected)
    );
    let before = std::fs::read(&case.settings)?;
    assert!(
        case.owner
            .borrow_mut()
            .apply_pending_tab_action()?
            .is_some()
    );
    assert!(
        case.owner
            .borrow_mut()
            .apply_pending_tab_action()?
            .is_none()
    );
    assert_ne!(before, std::fs::read(&case.settings)?);
    Ok(())
}

#[test]
fn failed_start_is_burned_and_nonce_is_independent() -> TestResult {
    let mut case = Case::new()?;
    let mut port = case.issue()?;
    assert_eq!(
        port.start_wrong_correlation(1),
        Err(TabStripProposalPortError::Rejected)
    );
    assert_eq!(
        port.start_result(1),
        Err(TabStripProposalPortError::Duplicate)
    );
    assert_eq!(
        port.start_result(2),
        Err(TabStripProposalPortError::Rejected)
    );
    Ok(())
}

#[test]
fn wrong_correlation_and_duplicate_terminal_do_not_reissue_plan() -> TestResult {
    let mut case = Case::new()?;
    let mut port = case.issue()?;
    port.start(1)?;
    assert_eq!(
        port.finish_wrong_correlation(2),
        Err(TabStripProposalPortError::Rejected)
    );
    assert_eq!(
        port.finish_result(2, Some(TabStripTabPlacement::EndOfStrip)),
        Err(TabStripProposalPortError::Duplicate)
    );
    port.finish(3, Some(TabStripTabPlacement::EndOfStrip))?;
    assert_eq!(
        port.finish_result(4, Some(TabStripTabPlacement::EndOfStrip)),
        Err(TabStripProposalPortError::Rejected)
    );
    assert!(matches!(
        case.owner.borrow_mut().apply_pending_tab_action()?,
        Some(WorkspaceTabOutcome::ReorderReport(_))
    ));
    assert!(
        case.owner
            .borrow_mut()
            .apply_pending_tab_action()?
            .is_none()
    );
    Ok(())
}

#[test]
fn newer_start_revokes_old_finish_and_old_cancel_preserves_cut() -> TestResult {
    let mut case = Case::new()?;
    let mut old = case.issue()?;
    old.start(1)?;
    let mut new = case.issue()?;
    new.start(2)?;
    let cut = case.owner.borrow().last_accepted_tab_drag_cut;
    old.cancel(3)?;
    assert_eq!(case.owner.borrow().last_accepted_tab_drag_cut, cut);
    new.finish(4, Some(TabStripTabPlacement::EndOfStrip))?;
    assert!(matches!(
        case.last(),
        Some(WorkspaceTabOutcome::ReorderQueued)
    ));
    let mut older = case.issue()?;
    older.start(5)?;
    let mut newest = case.issue()?;
    newest.start(6)?;
    older.finish(7, Some(TabStripTabPlacement::EndOfStrip))?;
    assert!(matches!(
        case.last(),
        Some(WorkspaceTabOutcome::DragRevoked)
    ));
    Ok(())
}

#[test]
fn borrow_rejection_does_not_consume_terminal() -> TestResult {
    let mut case = Case::new()?;
    let mut port = case.issue()?;
    port.start(1)?;
    let borrow = case.owner.borrow_mut();
    assert_eq!(
        port.finish_result(2, Some(TabStripTabPlacement::EndOfStrip)),
        Err(TabStripProposalPortError::Rejected)
    );
    drop(borrow);
    let outcome = case.last().ok_or("missing terminal borrow fault")?;
    assert!(matches!(
        outcome,
        WorkspaceTabOutcome::DeliveryFault(crate::WorkspaceProjectionError::OwnerBorrow)
    ));
    assert_eq!(
        crate::WorkspaceReportReceipt::from_outcome(outcome).severity(),
        crate::WorkspaceReportSeverity::Fatal,
    );
    port.finish(3, Some(TabStripTabPlacement::EndOfStrip))?;
    assert!(matches!(
        case.last(),
        Some(WorkspaceTabOutcome::ReorderQueued)
    ));
    Ok(())
}

#[test]
fn no_destination_and_invalid_placement_preserve_pending() -> TestResult {
    let mut case = Case::new()?;
    let mut port = case.issue()?;
    port.start(1)?;
    case.owner
        .borrow_mut()
        .queue_tab_selection(case.path.clone());
    port.finish(2, None)?;
    assert_eq!(
        case.owner.borrow().pending_tab_selection(),
        Some(case.path.as_path())
    );
    let mut uncommitted = case.issue()?;
    uncommitted.start(5)?;
    uncommitted
        .finish_uncommitted(6)
        .map_err(|error| format!("finish: {error:?}"))?;
    assert_eq!(
        case.owner.borrow().pending_tab_selection(),
        Some(case.path.as_path())
    );
    invalid_placement_preserves_pending(&mut case)?;
    Ok(())
}

fn invalid_placement_preserves_pending(case: &mut Case) -> TestResult {
    let mut other = case.issue()?;
    other.start(INVALID_PLACEMENT_START_NONCE)?;
    assert_eq!(
        other.finish_result(4, Some(TabStripTabPlacement::NewGroup)),
        Err(TabStripProposalPortError::Rejected)
    );
    assert_eq!(
        case.owner.borrow().pending_tab_selection(),
        Some(case.path.as_path())
    );
    Ok(())
}
