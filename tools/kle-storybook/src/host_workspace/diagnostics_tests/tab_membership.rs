#![cfg(test)]

use super::{FailureResultExt, TestResult, consumer};
use crate::host_types_runtime::host_workspace::diagnostics::{
    DiagnosticRecord, Disposition, PrimaryFailure,
};
use kle_storybook_host::{
    DocumentAdmissionError, DocumentSelectionError, DocumentSelectionOutcome,
    DocumentSelectionReport, GroupDocumentAddReport, SaveAttempt, SaveFailure, SaveOutcome,
    SaveStage, WorkspaceOperation, WorkspaceOwnerFault, WorkspaceSaveReport, WorkspaceTabOutcome,
};
use std::path::PathBuf;

const FRAME: u64 = 19;

#[test]
fn membership_payload_is_retained_and_success_is_observed() -> TestResult {
    let (_directory, mut consumer) = consumer()?;
    consumer.complete(
        vec![record(
            report(
                Ok(empty_save()),
                Some(selection(DocumentSelectionOutcome::OpenedText)),
                vec!["queued.md"],
                vec!["open.md"],
            ),
            Ok(5),
        )],
        Ok(()),
    )?;
    assert_eq!(consumer.delivered()[0].disposition, Disposition::Observed);
    assert_eq!(consumer.delivered()[0].disposition, Disposition::Observed);
    Ok(())
}

#[test]
fn membership_failed_save_attempt_inside_ok_report_is_known_failure() -> TestResult {
    let (_directory, mut consumer) = consumer()?;
    consumer.complete(
        vec![record(
            report(
                Ok(WorkspaceSaveReport {
                    attempts: vec![SaveAttempt {
                        stage: SaveStage::SettingsWrite,
                        outcome: SaveOutcome::Failed(SaveFailure::Io {
                            path: "settings.json".into(),
                            source: std::io::Error::other("write failed"),
                        }),
                    }],
                }),
                None,
                vec![],
                vec![],
            ),
            Ok(5),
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
fn membership_admission_error_is_known_failure() -> TestResult {
    let (_directory, mut consumer) = consumer()?;
    consumer.complete(
        vec![record(
            report(
                Err(DocumentAdmissionError::MissingExplicitField {
                    path: "settings.workspace",
                }),
                None,
                vec![],
                vec![],
            ),
            Ok(5),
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
fn membership_internal_first_selection_failure_is_fatal() -> TestResult {
    let (_directory, mut consumer) = consumer()?;
    let error = DocumentSelectionError::InvalidSlot { slot: 2, len: 0 };
    let terminal = consumer
        .complete(
            vec![record(
                report(
                    Ok(empty_save()),
                    Some(selection(DocumentSelectionOutcome::InternalFailure(error))),
                    vec![],
                    vec![],
                ),
                Ok(5),
            )],
            Ok(()),
        )
        .require_failure("fatal membership selection must terminate")?;
    assert!(matches!(terminal.0.primary, PrimaryFailure::EffectFault(_)));
    assert_eq!(consumer.delivered()[0].disposition, Disposition::Fatal);
    Ok(())
}

#[test]
fn membership_epoch_error_is_fatal() -> TestResult {
    let (_directory, mut consumer) = consumer()?;
    let terminal = consumer
        .complete(
            vec![record(
                report(Ok(empty_save()), None, vec![], vec![]),
                Err(WorkspaceOwnerFault::EpochOverflow),
            )],
            Ok(()),
        )
        .require_failure("membership epoch error must terminate")?;
    assert!(matches!(terminal.0.primary, PrimaryFailure::EffectFault(_)));
    assert_eq!(consumer.delivered()[0].disposition, Disposition::Fatal);
    Ok(())
}

fn record(
    outcome: GroupDocumentAddReport,
    binding_epoch: Result<u64, WorkspaceOwnerFault>,
) -> DiagnosticRecord {
    let outcome = WorkspaceTabOutcome::Membership(WorkspaceOperation {
        outcome,
        binding_epoch,
    });
    DiagnosticRecord::TabEffect {
        frame: FRAME,
        receipt: kle_storybook_host::WorkspaceReportReceipt::from_outcome(outcome),
    }
}

fn report(
    save_before_open: Result<WorkspaceSaveReport, DocumentAdmissionError>,
    first: Option<DocumentSelectionReport>,
    enqueued: Vec<&str>,
    to_open: Vec<&str>,
) -> GroupDocumentAddReport {
    GroupDocumentAddReport {
        to_open: to_open.into_iter().map(PathBuf::from).collect(),
        save_before_open,
        first,
        enqueued: enqueued.into_iter().map(PathBuf::from).collect(),
    }
}

fn selection(outcome: DocumentSelectionOutcome) -> DocumentSelectionReport {
    DocumentSelectionReport {
        outcome,
        append_save: None,
        unavailable: Vec::new(),
    }
}

fn empty_save() -> WorkspaceSaveReport {
    WorkspaceSaveReport { attempts: vec![] }
}
