#![cfg(test)]

use super::super::super::TestResult;
use crate::host_types_runtime::host_workspace::diagnostics::{DiagnosticRecord, Disposition};
use kle_storybook_host::{
    WorkspaceCloseOutcome, WorkspaceCloseReport, WorkspaceOperation, WorkspaceOwnerUnavailable,
    WorkspaceTabOutcome,
};

pub(super) fn close_unavailability_is_not_hidden_by_empty_detail_vectors() -> TestResult {
    let (_directory, mut consumer) = super::super::super::consumer()?;
    consumer.complete(close_records(), Ok(()))?;
    let delivered = consumer.delivered();
    assert_close_results(&delivered)
}

fn close_records() -> Vec<DiagnosticRecord> {
    [
        WorkspaceCloseOutcome::Unavailable(WorkspaceOwnerUnavailable::ConfirmClosePolicy),
        WorkspaceCloseOutcome::InvalidOthersIndex,
    ]
    .into_iter()
    .map(close_record)
    .collect()
}

fn close_record(outcome: WorkspaceCloseOutcome) -> DiagnosticRecord {
    let receipt = kle_storybook_host::WorkspaceReportReceipt::from_outcome(close_outcome(outcome));
    DiagnosticRecord::TabEffect { frame: 1, receipt }
}

fn close_outcome(outcome: WorkspaceCloseOutcome) -> WorkspaceTabOutcome {
    WorkspaceTabOutcome::Close(WorkspaceOperation {
        outcome: WorkspaceCloseReport {
            outcome,
            persistence: None,
            unavailable: Vec::new(),
            reselected_active: None,
        },
        binding_epoch: Ok(0),
    })
}

fn assert_close_results(
    delivered: &[&crate::host_types_runtime::host_workspace::diagnostics::DiagnosticSample],
) -> TestResult {
    assert_eq!(delivered.len(), 2);
    assert!(
        delivered
            .iter()
            .all(|sample| sample.disposition == Disposition::KnownFailure)
    );
    Ok(())
}
