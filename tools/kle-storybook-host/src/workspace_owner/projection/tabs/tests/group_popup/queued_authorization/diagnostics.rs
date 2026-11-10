use super::{Action, Scenario, TestResult, input, snapshot};
use crate::{HostError, WorkspaceReportSeverity, WorkspaceTabOutcome};
use std::error::Error;

#[test]
fn group_error_sources_keep_original_types() -> TestResult {
    let owner = crate::GroupPopupApplyError::from(crate::WorkspaceOwnerFault::EpochOverflow);
    let source = owner.source().ok_or("missing owner source")?;
    assert_eq!(
        source.downcast_ref::<crate::WorkspaceOwnerFault>(),
        Some(&crate::WorkspaceOwnerFault::EpochOverflow)
    );
    let catalog = crate::GroupPopupApplyError::from(HostError::StateBorrowConflict);
    let source = catalog.source().ok_or("missing catalog source")?;
    assert!(matches!(
        source.downcast_ref::<HostError>(),
        Some(HostError::StateBorrowConflict)
    ));
    Ok(())
}

#[test]
fn real_revoked_action_drains_as_known_failure_once() -> TestResult {
    let mut scenario = Scenario::new()?;
    let action = Action::Ungroup { id: "g".into() };
    input::enqueue(&mut scenario, &action)?;
    let reports = scenario.provider.workspace_report_log()?;
    let queued = reports.drain();
    assert_eq!(queued.len(), 1);
    assert_eq!(queued[0].severity(), WorkspaceReportSeverity::Observed);
    recolor(&scenario)?;
    let before = snapshot::capture(&scenario)?;
    assert!(scenario.provider.advance_workspace_update()?);
    let receipts = reports.drain();
    assert_eq!(receipts.len(), 1);
    assert_eq!(
        receipts[0].severity(),
        WorkspaceReportSeverity::KnownFailure
    );
    assert!(format!("{:?}", receipts[0]).contains("QueuedGroupProjectionChanged"));
    assert_pending_empty(&scenario);
    assert_eq!(snapshot::capture(&scenario)?, before);
    assert!(!scenario.provider.advance_workspace_update()?);
    assert!(reports.drain().is_empty());
    Ok(())
}

fn recolor(scenario: &Scenario) -> TestResult {
    let external = scenario
        .owner
        .borrow_mut()
        .apply_group_lifecycle(Action::Recolor {
            id: "g".into(),
            color_hex: "#4AD97A".into(),
        })?;
    external.binding_epoch?;
    assert!(!external.outcome?.has_failed());
    Ok(())
}

#[test]
fn catalog_state_borrow_conflict_remains_typed_fatal() -> TestResult {
    let mut scenario = Scenario::new()?;
    input::enqueue(&mut scenario, &Action::Ungroup { id: "g".into() })?;
    scenario.log.drain();
    let shared = active_shared(&scenario)?;
    let borrowed = shared.borrow_mut();
    assert!(scenario.provider.advance_workspace_update()?);
    let outcomes = scenario.log.drain();
    assert!(matches!(
        outcomes.as_slice(),
        [WorkspaceTabOutcome::GroupAuthorizationFault(
            HostError::StateBorrowConflict
        )]
    ));
    drop(borrowed);
    assert_pending_empty(&scenario);
    let receipt = crate::WorkspaceReportReceipt::from_outcome(
        outcomes.into_iter().next().ok_or("missing fault")?,
    );
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::Fatal);
    assert!(!scenario.provider.advance_workspace_update()?);
    Ok(())
}

#[test]
fn real_catalog_borrow_failure_exposes_host_error_source() -> TestResult {
    let mut scenario = Scenario::new()?;
    input::enqueue(&mut scenario, &Action::Ungroup { id: "g".into() })?;
    let shared = active_shared(&scenario)?;
    let borrowed = shared.borrow_mut();
    let error = take_group_error(&scenario)?;
    assert!(matches!(
        error
            .source()
            .and_then(|source| source.downcast_ref::<HostError>()),
        Some(HostError::StateBorrowConflict)
    ));
    drop(borrowed);
    assert_pending_empty(&scenario);
    Ok(())
}

fn active_shared(
    scenario: &Scenario,
) -> TestResult<std::rc::Rc<std::cell::RefCell<crate::host::State>>> {
    let owner = scenario.owner.borrow();
    let (_, host) = owner
        .coordinator
        .registry_for_owner()
        .owner_active_record()
        .ok_or("active record")?;
    Ok(host.ok_or("active text")?.shared())
}

fn assert_pending_empty(scenario: &Scenario) {
    assert!(
        scenario
            .owner
            .borrow()
            .pending_group_popup_action()
            .is_none()
    );
}

fn take_group_error(scenario: &Scenario) -> TestResult<crate::GroupPopupApplyError> {
    match scenario
        .owner
        .borrow_mut()
        .apply_pending_group_popup_action()
    {
        Err(error) => Ok(error),
        Ok(_) => Err("catalog borrow conflict was accepted".into()),
    }
}
