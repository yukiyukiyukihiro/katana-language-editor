use super::support::{Case, Kind, TestResult};
use crate::{
    HostError, WorkspaceProjectionError, WorkspaceReportReceipt, WorkspaceReportSeverity,
    WorkspaceTabOutcome,
};
use katana_ui_core::egui::text_command_surface::TabStripProposalPortError;
use std::rc::Rc;

#[test]
fn ordinary_catalog_borrow_is_fatal_without_queueing() -> TestResult {
    let mut case = Case::new()?;
    let shared = {
        let owner = case.owner.borrow();
        let (_, host) = owner
            .coordinator
            .registry_for_owner()
            .owner_active_record()
            .ok_or("active record")?;
        host.ok_or("active text")?.shared()
    };
    let held = shared.try_borrow_mut()?;
    reject(&mut case)?;
    let fault = take_fault(&case)?;
    assert!(matches!(
        fault,
        WorkspaceProjectionError::Host(HostError::StateBorrowConflict)
    ));
    assert_fatal(fault);
    drop(held);
    assert!(case.owner.borrow().pending_group_popup_action().is_none());
    Ok(())
}

#[test]
fn ordinary_owner_borrow_is_not_reported_as_old_projection() -> TestResult {
    let mut case = Case::new()?;
    let log = case.owner.borrow().projection.tabs.clone();
    let owner = Rc::clone(&case.owner);
    let held = owner.try_borrow_mut()?;
    reject(&mut case)?;
    let mut outcomes = log.drain();
    assert_eq!(outcomes.len(), 1);
    let WorkspaceTabOutcome::DeliveryFault(fault) = outcomes.remove(0) else {
        return Err("owner borrow was downgraded".into());
    };
    assert!(matches!(fault, WorkspaceProjectionError::OwnerBorrow));
    assert_fatal(fault);
    drop(held);
    assert!(case.owner.borrow().pending_group_popup_action().is_none());
    Ok(())
}

#[test]
fn ordinary_port_borrow_is_fatal_without_queueing() -> TestResult {
    let mut case = Case::new()?;
    let session = case
        .owner
        .borrow()
        .projection
        .retained_tabs
        .clone()
        .ok_or("session")?;
    let held = session.port.try_borrow_mut()?;
    reject(&mut case)?;
    let fault = take_fault(&case)?;
    assert!(matches!(fault, WorkspaceProjectionError::TabPortBorrow));
    assert_fatal(fault);
    drop(held);
    assert!(case.owner.borrow().pending_group_popup_action().is_none());
    Ok(())
}

#[test]
fn missing_active_port_is_a_typed_fatal_fault() -> TestResult {
    let mut case = Case::new()?;
    let session = case
        .owner
        .borrow()
        .projection
        .retained_tabs
        .clone()
        .ok_or("session")?;
    let previous = session.port.try_borrow_mut()?.take();
    reject(&mut case)?;
    let fault = take_fault(&case)?;
    assert!(matches!(fault, WorkspaceProjectionError::MissingTabPort));
    assert_fatal(fault);
    *session.port.try_borrow_mut()? = previous;
    assert!(case.owner.borrow().pending_group_popup_action().is_none());
    Ok(())
}

fn reject(case: &mut Case) -> TestResult {
    let operation = case.operation(Kind::Ungroup);
    assert_eq!(
        case.forward(1, operation),
        Err(TabStripProposalPortError::Rejected)
    );
    Ok(())
}

fn take_fault(case: &Case) -> TestResult<WorkspaceProjectionError> {
    let mut outcomes = case.owner.borrow().projection.tabs.drain();
    assert_eq!(outcomes.len(), 1);
    match outcomes.remove(0) {
        WorkspaceTabOutcome::DeliveryFault(error) => Ok(error),
        other => Err(format!("delivery fault was downgraded: {other:?}").into()),
    }
}

fn assert_fatal(error: WorkspaceProjectionError) {
    let receipt = WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::DeliveryFault(error));
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::Fatal);
}
