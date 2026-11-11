use super::{FailureResultExt, TestResult, consumer};
use crate::host_types_runtime::host_workspace::diagnostics::{
    DiagnosticRecord, Disposition, PrimaryFailure, WorkspaceDiagnosticConsumer,
};
use kle_storybook_host::{
    DocumentSelectionError, DocumentSelectionOutcome, DocumentSelectionReport,
    WorkspaceDialogOutcome, WorkspaceOperation, WorkspaceOwnerFault,
};
const DIALOG_FRAME: u64 = 9;

fn dialog(outcome: WorkspaceDialogOutcome) -> DiagnosticRecord {
    DiagnosticRecord::DialogEffect {
        frame: DIALOG_FRAME,
        outcome,
    }
}

fn selected(binding_epoch: Result<u64, WorkspaceOwnerFault>) -> WorkspaceDialogOutcome {
    WorkspaceDialogOutcome::Selection(WorkspaceOperation {
        outcome: DocumentSelectionReport {
            outcome: DocumentSelectionOutcome::RetainedUnloaded(
                DocumentSelectionError::InvalidSlot { slot: 1, len: 0 },
            ),
            append_save: None,
            unavailable: Vec::new(),
        },
        binding_epoch,
    })
}

#[test]
fn missing_filename_is_retained_as_known_failure() -> TestResult {
    let (_directory, mut diagnostics) = consumer()?;
    diagnostics.complete(
        vec![dialog(WorkspaceDialogOutcome::MissingFilename)],
        Ok(()),
    )?;
    assert_eq!(
        diagnostics.delivered()[0].disposition,
        Disposition::KnownFailure
    );
    assert_eq!(
        diagnostics.latest_failure().ok_or("latest")?.disposition,
        Disposition::KnownFailure
    );
    Ok(())
}

#[test]
fn selection_report_failure_remains_known_failure() -> TestResult {
    let (_directory, mut diagnostics) = consumer()?;
    diagnostics.complete(vec![dialog(selected(Ok(0)))], Ok(()))?;
    assert_eq!(
        diagnostics.delivered()[0].disposition,
        Disposition::KnownFailure
    );
    Ok(())
}

#[test]
fn binding_fault_is_fatal_and_preserved() -> TestResult {
    let (_directory, mut diagnostics) = consumer()?;
    let error = diagnostics
        .complete(
            vec![dialog(selected(Err(WorkspaceOwnerFault::EpochOverflow)))],
            Ok(()),
        )
        .require_failure("binding fault is fatal")?;
    assert!(matches!(error.0.primary, PrimaryFailure::EffectFault(_)));
    assert!(matches!(
        error.0.boundary.samples[0].record,
        DiagnosticRecord::DialogEffect {
            outcome: WorkspaceDialogOutcome::Selection(_),
            ..
        }
    ));
    Ok(())
}

#[test]
fn successful_dialog_effects_are_observed_in_fifo_order() -> TestResult {
    let (_directory, mut diagnostics) = consumer()?;
    diagnostics.complete(
        vec![
            dialog(WorkspaceDialogOutcome::Updated),
            dialog(WorkspaceDialogOutcome::Closed),
        ],
        Ok(()),
    )?;
    assert_eq!(diagnostics.delivered_count(), 2);
    assert!(
        diagnostics
            .delivered()
            .iter()
            .all(|sample| sample.disposition == Disposition::Observed)
    );
    assert!(format!("{:?}", diagnostics.delivered()[0].record).contains("Updated"));
    assert!(format!("{:?}", diagnostics.delivered()[1].record).contains("Closed"));
    Ok(())
}

#[test]
fn writer_failure_keeps_dialog_record_and_known_failure() -> TestResult {
    let case = super::writer::WriterCase::new(super::writer::Behavior::Zero)?;
    let mut diagnostics = WorkspaceDiagnosticConsumer::new(case.writer);
    let error = diagnostics
        .complete(
            vec![dialog(WorkspaceDialogOutcome::MissingFilename)],
            Ok(()),
        )
        .require_failure("writer failure is terminal")?;
    assert_eq!(error.0.boundary.samples.len(), 1);
    assert_eq!(error.0.boundary.acked_prefix, 0);
    assert_eq!(
        error.0.boundary.samples[0].disposition,
        Disposition::KnownFailure
    );
    assert!(matches!(
        error.0.boundary.samples[0].record,
        DiagnosticRecord::DialogEffect { .. }
    ));
    Ok(())
}
