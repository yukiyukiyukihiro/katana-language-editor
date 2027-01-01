#![cfg(test)]

use super::super::{FailureResultExt, TestResult, consumer};
use crate::host_types_runtime::host_workspace::diagnostics::{DiagnosticRecord, Disposition};
use kle_storybook_host::{
    DocumentSelectionOutcome, DocumentSelectionReport, SaveAttempt, SaveFailure, SaveOutcome,
    SaveStage, WorkspaceOperation, WorkspaceOwnerFault, WorkspaceSaveReport, WorkspaceTabOutcome,
    WorkspaceTabRejection,
};

#[path = "cases/close.rs"]
mod close;

const GROUP_BINDING_EPOCH: u64 = 3;

pub(super) fn tab_effect_reports_keep_typed_payload_classification_and_fifo_order() -> TestResult {
    let (_directory, mut consumer) = consumer()?;
    let result = consumer.complete(tab_records()?, Ok(()));
    let failure = result.require_failure("fatal tab outcome must terminate")?;
    let delivered = consumer.delivered();
    assert_primary_fault(&failure)?;
    assert_classifications(&delivered)?;
    assert_fifo_frames(&delivered)?;
    Ok(())
}

fn tab_records() -> TestResult<Vec<DiagnosticRecord>> {
    let failed_save = failed_save_report();
    Ok(vec![
        tab_record(11, WorkspaceTabOutcome::Unchanged),
        tab_record(
            12,
            WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::OldProjection),
        ),
        tab_record(
            13,
            WorkspaceTabOutcome::Fault(WorkspaceOwnerFault::EpochOverflow),
        ),
        group_record(14, failed_save),
        selection_fault_record(15),
    ])
}

fn failed_save_report() -> WorkspaceSaveReport {
    WorkspaceSaveReport {
        attempts: vec![SaveAttempt {
            stage: SaveStage::SettingsWrite,
            outcome: SaveOutcome::Failed(SaveFailure::Io {
                path: "settings.json".into(),
                source: std::io::Error::other("write failed"),
            }),
        }],
    }
}

fn group_record(frame: u64, report: WorkspaceSaveReport) -> DiagnosticRecord {
    tab_record(
        frame,
        WorkspaceTabOutcome::Group(WorkspaceOperation {
            outcome: Ok(report),
            binding_epoch: Ok(GROUP_BINDING_EPOCH),
        }),
    )
}

fn selection_fault_record(frame: u64) -> DiagnosticRecord {
    tab_record(
        frame,
        WorkspaceTabOutcome::Selection(WorkspaceOperation {
            outcome: DocumentSelectionReport {
                outcome: DocumentSelectionOutcome::OpenedText,
                append_save: None,
                unavailable: Vec::new(),
            },
            binding_epoch: Err(WorkspaceOwnerFault::EpochOverflow),
        }),
    )
}

fn tab_record(frame: u64, outcome: WorkspaceTabOutcome) -> DiagnosticRecord {
    DiagnosticRecord::TabEffect {
        frame,
        receipt: kle_storybook_host::WorkspaceReportReceipt::from_outcome(outcome),
    }
}

fn assert_primary_fault(
    failure: &crate::host_types_runtime::host_workspace::diagnostics::StorybookRootError,
) -> TestResult {
    assert!(matches!(
        failure.0.primary,
        crate::host_types_runtime::host_workspace::diagnostics::PrimaryFailure::EffectFault(_)
    ));
    Ok(())
}

fn assert_classifications(
    delivered: &[&crate::host_types_runtime::host_workspace::diagnostics::DiagnosticSample],
) -> TestResult {
    assert_eq!(delivered.len(), 5);
    assert_eq!(
        delivered
            .iter()
            .map(|sample| &sample.disposition)
            .collect::<Vec<_>>(),
        [
            &Disposition::Observed,
            &Disposition::KnownFailure,
            &Disposition::Fatal,
            &Disposition::KnownFailure,
            &Disposition::Fatal,
        ]
    );
    Ok(())
}

fn assert_fifo_frames(
    delivered: &[&crate::host_types_runtime::host_workspace::diagnostics::DiagnosticSample],
) -> TestResult {
    let frames: Vec<_> = delivered
        .iter()
        .map(|sample| match &sample.record {
            DiagnosticRecord::TabEffect { frame, .. } => Ok(*frame),
            _ => Err("tab record was replaced or reordered"),
        })
        .collect::<Result<_, _>>()?;
    assert_eq!(frames, [11, 12, 13, 14, 15]);
    Ok(())
}

pub(super) fn close_unavailability_is_not_hidden_by_empty_detail_vectors() -> TestResult {
    close::close_unavailability_is_not_hidden_by_empty_detail_vectors()
}
