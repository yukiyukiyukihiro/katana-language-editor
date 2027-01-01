#![cfg(test)]

use super::writer::{Behavior, WriterCase};
use super::{FailureResultExt, TestResult, consumer};
use crate::host_types_runtime::host_workspace::diagnostics::{
    DiagnosticRecord, Disposition, PrimaryFailure, WorkspaceDiagnosticConsumer,
};
use kle_storybook_host::{
    HostError, WorkspaceOwnerFault, WorkspaceReportReceipt, WorkspaceTabOutcome,
    WorkspaceTabRejection,
};

fn record(outcome: WorkspaceTabOutcome) -> DiagnosticRecord {
    DiagnosticRecord::TabEffect {
        frame: super::EFFECT_FRAME,
        receipt: WorkspaceReportReceipt::from_outcome(outcome),
    }
}

fn stale() -> DiagnosticRecord {
    record(WorkspaceTabOutcome::Rejected(
        WorkspaceTabRejection::QueuedGroupProjectionChanged,
    ))
}

#[test]
fn revoked_group_is_delivered_once_without_terminating() -> TestResult {
    let (_directory, mut consumer) = consumer()?;
    consumer.complete(vec![stale()], Ok(()))?;
    assert_eq!(consumer.delivered_count(), 1);
    assert_eq!(consumer.pending_len(), 0);
    let failure = consumer.latest_failure().ok_or("missing known failure")?;
    assert_eq!(failure.disposition, Disposition::KnownFailure);
    assert!(format!("{:?}", failure.record).contains("QueuedGroupProjectionChanged"));
    consumer.complete(Vec::new(), Ok(()))?;
    assert_eq!(consumer.delivered_count(), 1);
    Ok(())
}

#[test]
fn revoked_group_delivery_failure_is_terminal() -> TestResult {
    let case = WriterCase::new(Behavior::ReadOnly)?;
    let mut consumer = WorkspaceDiagnosticConsumer::new(case.writer);
    let error = consumer
        .complete(vec![stale()], Ok(()))
        .require_failure("delivery")?;
    assert!(matches!(error.0.primary, PrimaryFailure::Delivery(_)));
    assert_eq!(error.0.boundary.acked_prefix, 0);
    Ok(())
}

#[test]
fn group_catalog_and_owner_faults_remain_fatal() -> TestResult {
    for outcome in [
        WorkspaceTabOutcome::GroupAuthorizationFault(HostError::StateBorrowConflict),
        WorkspaceTabOutcome::Fault(WorkspaceOwnerFault::EpochOverflow),
        WorkspaceTabOutcome::Fault(WorkspaceOwnerFault::TabProjectionChanged),
        WorkspaceTabOutcome::DeliveryFault(
            kle_storybook_host::WorkspaceProjectionError::OwnerBorrow,
        ),
        WorkspaceTabOutcome::DeliveryFault(
            kle_storybook_host::WorkspaceProjectionError::TabPortBorrow,
        ),
        WorkspaceTabOutcome::DeliveryFault(
            kle_storybook_host::WorkspaceProjectionError::MissingTabPort,
        ),
    ] {
        let (_directory, mut consumer) = consumer()?;
        let error = consumer
            .complete(vec![record(outcome)], Ok(()))
            .require_failure("fatal")?;
        assert!(matches!(error.0.primary, PrimaryFailure::EffectFault(_)));
    }
    Ok(())
}
