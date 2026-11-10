use super::support::{Case, TestResult};
use katana_ui_core::egui::text_command_surface::{
    TabStripProposal, TabStripProposalOperation, TabStripProposalOrigin,
};

fn retained(case: &Case) -> TestResult<std::rc::Rc<super::super::RetainedTabSession>> {
    case.owner
        .borrow()
        .projection
        .retained_tabs
        .clone()
        .ok_or_else(|| "missing session".into())
}

#[test]
fn relay_recovers_actual_proposal_without_applying_it() -> TestResult {
    let mut case = Case::new()?;
    let _port = case.issue()?;
    let session = retained(&case)?;
    let proposal = TabStripProposal::new(
        33,
        session.correlation.clone(),
        TabStripProposalOperation::SelectNext,
    )
    .with_origin(TabStripProposalOrigin::Navigation);
    let recovered = session
        .relay(proposal)
        .map_err(|_| "relay rejected actual proposal")?;
    assert_eq!(recovered.nonce(), 33);
    assert_eq!(recovered.correlation(), session.correlation);
    assert_eq!(recovered.origin(), Some(TabStripProposalOrigin::Navigation));
    assert!(matches!(
        recovered.into_operation(),
        TabStripProposalOperation::SelectNext
    ));
    assert!(session.mailbox.borrow().is_none());
    assert!(case.owner.borrow().pending_tab_selection().is_none());
    Ok(())
}

#[test]
fn occupied_mailbox_rejects_and_clears_without_starting() -> TestResult {
    let mut case = Case::new()?;
    let mut port = case.issue()?;
    let session = retained(&case)?;
    *session.mailbox.borrow_mut() = Some(TabStripProposal::new(
        99,
        session.correlation.clone(),
        TabStripProposalOperation::SelectNext,
    ));
    assert!(port.start_result(1).is_err());
    assert!(session.mailbox.borrow().is_none());
    assert!(matches!(
        session.outcomes.drain().as_slice(),
        [crate::WorkspaceTabOutcome::DeliveryFault(
            crate::WorkspaceProjectionError::TabRelayOccupied
        )]
    ));
    assert!(case.owner.borrow().last_accepted_tab_drag_cut.is_none());
    port.start(2)?;
    Ok(())
}

#[test]
fn mailbox_borrow_rejects_before_dispatch() -> TestResult {
    let mut case = Case::new()?;
    let mut port = case.issue()?;
    let session = case
        .owner
        .borrow()
        .projection
        .retained_tabs
        .clone()
        .ok_or("missing session")?;
    let borrow = session.mailbox.borrow_mut();
    assert!(port.start_result(1).is_err());
    drop(borrow);
    assert!(matches!(
        session.outcomes.drain().as_slice(),
        [crate::WorkspaceTabOutcome::DeliveryFault(
            crate::WorkspaceProjectionError::TabRelayBorrow
        )]
    ));
    port.start(2)?;
    Ok(())
}

#[test]
fn dispatch_reentry_rejects_before_delivery() -> TestResult {
    let mut case = Case::new()?;
    let mut port = case.issue()?;
    let session = case
        .owner
        .borrow()
        .projection
        .retained_tabs
        .clone()
        .ok_or("missing session")?;
    session.dispatching.set(true);
    assert!(port.start_result(1).is_err());
    assert!(session.dispatching.get());
    session.dispatching.set(false);
    assert!(matches!(
        session.outcomes.drain().as_slice(),
        [crate::WorkspaceTabOutcome::DeliveryFault(
            crate::WorkspaceProjectionError::TabDispatchReentry
        )]
    ));
    port.start(2)?;
    Ok(())
}

#[test]
fn proposals_borrow_rejects_before_delivery() -> TestResult {
    let mut case = Case::new()?;
    let mut port = case.issue()?;
    let session = case
        .owner
        .borrow()
        .projection
        .retained_tabs
        .clone()
        .ok_or("missing session")?;
    let proposals = session.proposals.borrow_mut();
    assert!(port.start_result(1).is_err());
    drop(proposals);
    assert!(matches!(
        session.outcomes.drain().as_slice(),
        [crate::WorkspaceTabOutcome::DeliveryFault(
            crate::WorkspaceProjectionError::TabRelayBorrow
        )]
    ));
    assert!(session.mailbox.borrow().is_none());
    port.start(2)?;
    Ok(())
}

#[test]
fn duplicate_nonce_is_not_a_delivery_fault() -> TestResult {
    let mut case = Case::new()?;
    let mut port = case.issue()?;
    port.start(1)?;
    let session = case
        .owner
        .borrow()
        .projection
        .retained_tabs
        .clone()
        .ok_or("missing session")?;
    session.outcomes.drain();
    let mut next = case.issue()?;
    assert!(next.select_next_result(1).is_err());
    assert!(session.outcomes.drain().is_empty());
    Ok(())
}
