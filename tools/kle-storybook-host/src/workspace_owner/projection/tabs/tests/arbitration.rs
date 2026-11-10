use super::*;
use katana_ui_core::egui::text_command_surface::TabStripProposalOrigin as Origin;

#[path = "arbitration/direct.rs"]
mod direct;
#[path = "arbitration/popup.rs"]
mod popup;
#[path = "arbitration/scenarios.rs"]
mod scenarios;

fn send(
    case: &mut Case,
    nonce: u64,
    operation: TabStripProposalOperation,
    origin: Origin,
) -> TestResult {
    case.handle
        .forward_once(
            TabStripProposal::new(nonce, case.correlation.clone(), operation).with_origin(origin),
        )
        .map_err(|error| format!("tab proposal refused: {error:?}").into())
}

#[test]
fn component_trailing_close_survives_navigation_and_strip_in_reverse_order() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let identity = fixture::record_identity(&case, 2)?;
    let close = TabStripProposalOperation::RequestClose(case.tabs[2].clone());
    let select = TabStripProposalOperation::SelectTab(case.tabs[1].clone());
    send(&mut case, 1, close, Origin::TrailingControl)?;
    send(
        &mut case,
        2,
        TabStripProposalOperation::SelectNext,
        Origin::Navigation,
    )?;
    send(&mut case, 3, select, Origin::TabBody)?;
    assert_eq!(
        case.owner.borrow().pending_tab_close_identity(),
        Some(identity)
    );
    assert_close_outcomes(&case);
    case.advance_workspace_update()?;
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::Close(_)]
    ));
    Ok(())
}

fn assert_close_outcomes(case: &Case) {
    assert!(matches!(
        case.log.drain().as_slice(),
        [
            WorkspaceTabOutcome::CloseQueued(_),
            WorkspaceTabOutcome::Unchanged,
            WorkspaceTabOutcome::Unchanged
        ]
    ));
}

#[test]
fn component_navigation_beats_strip_and_equal_rank_uses_latest() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    send(
        &mut case,
        1,
        TabStripProposalOperation::SelectNext,
        Origin::Navigation,
    )?;
    let select = TabStripProposalOperation::SelectTab(case.tabs[2].clone());
    send(&mut case, 2, select, Origin::TabBody)?;
    send(
        &mut case,
        3,
        TabStripProposalOperation::SelectPrevious,
        Origin::Navigation,
    )?;
    assert_navigation_outcomes(&case);
    case.advance_workspace_update()?;
    assert_eq!(case.owner.borrow().view().raw_active_index, Some(2));
    Ok(())
}

fn assert_navigation_outcomes(case: &Case) {
    assert_eq!(
        case.owner.borrow().pending_tab_selection(),
        Some(case.files[2].as_path())
    );
    assert!(matches!(
        case.log.drain().as_slice(),
        [
            WorkspaceTabOutcome::SelectionQueued(_),
            WorkspaceTabOutcome::Unchanged,
            WorkspaceTabOutcome::SelectionQueued(_)
        ]
    ));
}

#[test]
fn component_group_consumer_keeps_phase_and_direct_queue_resets_it() -> TestResult {
    use crate::workspace_owner::pending_tab_action::TabActionPhase;
    let mut case = Case::new(Some(0), false)?;
    let close = TabStripProposalOperation::RequestClose(case.tabs[2].clone());
    send(&mut case, 1, close, Origin::TrailingControl)?;
    {
        let mut owner = case.owner.borrow_mut();
        assert!(owner.apply_pending_group_popup_action()?.is_none());
        assert!(matches!(
            owner.pending_tab_action.phase,
            Some(TabActionPhase::TrailingClose)
        ));
        owner.queue_tab_selection(case.files[1].clone());
        assert!(owner.pending_tab_action.phase.is_none());
    }
    case.advance_workspace_update()?;
    assert!(case.owner.borrow().pending_tab_action.phase.is_none());
    assert_eq!(case.owner.borrow().view().raw_active_index, Some(1));
    Ok(())
}

#[test]
fn component_unoffered_drag_retains_close_and_typed_rejection() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let close = TabStripProposalOperation::RequestClose(case.tabs[2].clone());
    send(&mut case, 1, close, Origin::TrailingControl)?;
    let drag = TabStripProposalOperation::StartDrag(case.tabs[1].clone());
    assert!(case.forward(2, drag).is_err());
    assert!(matches!(
        case.log.drain().as_slice(),
        [
            WorkspaceTabOutcome::CloseQueued(_),
            WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::OperationNotOffered)
        ]
    ));
    assert!(case.owner.borrow().pending_tab_close_identity().is_some());
    case.advance_workspace_update()?;
    Ok(())
}
