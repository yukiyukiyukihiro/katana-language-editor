#![cfg(test)]

use super::{FailureResultExt, TestResult, consumer};
use crate::host_types_runtime::host_workspace::diagnostics::{
    DiagnosticRecord, Disposition, PrimaryFailure,
};
use kle_storybook_host::{
    DirectDocumentRestoreReport, DocumentAdmissionError, DocumentSelectionError,
    DocumentSelectionOutcome, DocumentSelectionReport, SaveAttempt, SaveFailure, SaveOutcome,
    SaveStage, WorkspaceOperation, WorkspaceOwnerFault, WorkspaceSaveReport, WorkspaceTabOutcome,
};

const FRAME: u64 = 19;

#[test]
fn restore_none_is_observed_and_report_payload_is_retained() -> TestResult {
    let (_directory, mut first_consumer) = consumer()?;
    first_consumer.complete(vec![record(None, Ok(4))], Ok(()))?;
    assert_eq!(
        first_consumer.delivered()[0].disposition,
        Disposition::Observed
    );

    let (_directory, mut second_consumer) = consumer()?;
    second_consumer.complete(
        vec![record(
            Some(restore(
                DocumentSelectionOutcome::OpenedText,
                Ok(empty_save()),
            )),
            Ok(4),
        )],
        Ok(()),
    )?;
    assert_eq!(
        second_consumer.delivered()[0].disposition,
        Disposition::Observed
    );
    Ok(())
}

#[test]
fn restore_internal_selection_failure_is_fatal() -> TestResult {
    let (_directory, mut consumer) = consumer()?;
    let error = DocumentSelectionError::InvalidSlot { slot: 2, len: 0 };
    let terminal = consumer
        .complete(
            vec![record(
                Some(restore(
                    DocumentSelectionOutcome::InternalFailure(error),
                    Ok(empty_save()),
                )),
                Ok(4),
            )],
            Ok(()),
        )
        .require_failure("fatal restore selection must terminate")?;
    assert!(matches!(terminal.0.primary, PrimaryFailure::EffectFault(_)));
    assert_eq!(consumer.delivered()[0].disposition, Disposition::Fatal);
    Ok(())
}

#[test]
fn restore_final_save_failed_attempt_inside_ok_report_is_known_failure() -> TestResult {
    let (_directory, mut consumer) = consumer()?;
    let save = WorkspaceSaveReport {
        attempts: vec![SaveAttempt {
            stage: SaveStage::SettingsWrite,
            outcome: SaveOutcome::Failed(SaveFailure::Io {
                path: "settings.json".into(),
                source: std::io::Error::other("write failed"),
            }),
        }],
    };
    consumer.complete(
        vec![record(
            Some(restore(DocumentSelectionOutcome::OpenedText, Ok(save))),
            Ok(4),
        )],
        Ok(()),
    )?;
    assert_eq!(
        consumer.delivered()[0].disposition,
        Disposition::KnownFailure
    );
    Ok(())
}

#[test]
fn restore_epoch_error_is_fatal() -> TestResult {
    let (_directory, mut consumer) = consumer()?;
    let terminal = consumer
        .complete(
            vec![record(None, Err(WorkspaceOwnerFault::EpochOverflow))],
            Ok(()),
        )
        .require_failure("restore epoch error must terminate")?;
    assert!(matches!(terminal.0.primary, PrimaryFailure::EffectFault(_)));
    assert_eq!(consumer.delivered()[0].disposition, Disposition::Fatal);
    Ok(())
}

fn record(
    outcome: Option<DirectDocumentRestoreReport>,
    binding_epoch: Result<u64, WorkspaceOwnerFault>,
) -> DiagnosticRecord {
    let outcome = WorkspaceTabOutcome::Restore(WorkspaceOperation {
        outcome,
        binding_epoch,
    });
    DiagnosticRecord::TabEffect {
        frame: FRAME,
        receipt: kle_storybook_host::WorkspaceReportReceipt::from_outcome(outcome),
    }
}

fn restore(
    selection: DocumentSelectionOutcome,
    final_save: Result<WorkspaceSaveReport, DocumentAdmissionError>,
) -> DirectDocumentRestoreReport {
    DirectDocumentRestoreReport {
        path: "restored.md".into(),
        saved_pin: false,
        selection: DocumentSelectionReport {
            outcome: selection,
            append_save: None,
            unavailable: Vec::new(),
        },
        final_save,
    }
}

fn empty_save() -> WorkspaceSaveReport {
    WorkspaceSaveReport { attempts: vec![] }
}
