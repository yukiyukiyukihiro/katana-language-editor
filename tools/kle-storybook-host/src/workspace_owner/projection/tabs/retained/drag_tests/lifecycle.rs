use super::support::{Case, TestResult};
use crate::WorkspaceTabOutcome;
use katana_ui_core::egui::text_command_surface::{TabStripProposalPortError, TabStripTabPlacement};

#[test]
fn owner_drop_still_acknowledges_cancel() -> TestResult {
    let mut case = Case::new()?;
    let mut port = case.issue()?;
    port.start(1)?;
    let weak = std::rc::Rc::downgrade(&case.owner);
    drop(case);
    assert!(weak.upgrade().is_none());
    port.cancel(2)?;
    Ok(())
}

#[test]
fn owner_drop_finish_is_acknowledged_as_revoked() -> TestResult {
    let mut case = Case::new()?;
    let mut port = case.issue()?;
    port.start(1)?;
    let log = case.owner.borrow().projection.tabs.clone();
    drop(case);
    port.finish(2, Some(TabStripTabPlacement::EndOfStrip))?;
    assert!(matches!(
        log.drain().last(),
        Some(WorkspaceTabOutcome::DragRevoked)
    ));
    Ok(())
}

#[test]
fn owner_borrow_failure_burns_start() -> TestResult {
    let mut case = Case::new()?;
    let mut port = case.issue()?;
    let owner = case.owner.borrow_mut();
    assert_eq!(
        port.start_result(1),
        Err(TabStripProposalPortError::Rejected)
    );
    drop(owner);
    assert_eq!(
        port.start_result(2),
        Err(TabStripProposalPortError::Rejected)
    );
    Ok(())
}

#[test]
fn model_aba_revokes_old_terminal() -> TestResult {
    let mut case = Case::new()?;
    let mut port = case.issue()?;
    port.start(1)?;
    let id = case
        .owner
        .borrow()
        .coordinator
        .registry_for_owner()
        .owner_tab_record(1)
        .ok_or("missing record")?
        .0;
    for _ in 0..2 {
        let mut owner = case.owner.borrow_mut();
        let slot = owner.resolve_record_slot(id).ok_or("missing record")?;
        owner.toggle_pin(slot)?.binding_epoch?;
    }
    port.finish(2, Some(TabStripTabPlacement::EndOfStrip))?;
    assert!(matches!(
        case.last(),
        Some(WorkspaceTabOutcome::DragRevoked)
    ));
    assert!(
        case.owner
            .borrow_mut()
            .apply_pending_tab_action()?
            .is_none()
    );
    Ok(())
}
