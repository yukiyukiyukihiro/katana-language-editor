use super::*;
use crate::{
    DirectDocumentRestoreReport, DocumentSelectionOutcome, DocumentSelectionReport,
    GroupDocumentAddReport, SaveAttempt, SaveFailure, SaveOutcome, SaveStage, WorkspaceOwnerFault,
};
use std::path::PathBuf;

type TestResult = Result<(), Box<dyn std::error::Error>>;
const GROUP_BINDING_EPOCH: u64 = 3;
const RESTORE_BINDING_EPOCH: u64 = 4;

#[path = "workspace_diagnostics_tests/shared_classification.rs"]
mod shared_classification;

#[path = "workspace_diagnostics_tests/creation.rs"]
mod creation;

#[path = "workspace_diagnostics_tests/queued.rs"]
mod queued;

#[test]
fn applied_bulk_close_is_distinct_from_single_and_rejected_close() -> TestResult {
    for (outcome, processed) in [
        (WorkspaceCloseOutcome::BulkProcessed, true),
        (WorkspaceCloseOutcome::Closed { path: None }, false),
        (WorkspaceCloseOutcome::InvalidOthersIndex, false),
    ] {
        let receipt =
            WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::Close(WorkspaceOperation {
                outcome: WorkspaceCloseReport {
                    outcome,
                    persistence: None,
                    unavailable: Vec::new(),
                    reselected_active: None,
                },
                binding_epoch: Ok(GROUP_BINDING_EPOCH),
            }));
        assert!(receipt.queued_bulk_close_scope().is_none());
        assert_eq!(
            receipt.bulk_close_outcome().map(|op| &op.binding_epoch),
            processed.then_some(&Ok(GROUP_BINDING_EPOCH))
        );
    }
    Ok(())
}

#[test]
fn bulk_close_reports_an_internal_reselection_failure_as_fatal() {
    let receipt =
        WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::Close(WorkspaceOperation {
            outcome: WorkspaceCloseReport {
                outcome: WorkspaceCloseOutcome::BulkProcessed,
                persistence: None,
                unavailable: vec![crate::WorkspaceOwnerUnavailable::ClosedTabPreviews],
                reselected_active: Some(Box::new(DocumentSelectionReport {
                    outcome: DocumentSelectionOutcome::InternalFailure(
                        crate::DocumentSelectionError::InvalidSlot { slot: 1, len: 1 },
                    ),
                    append_save: None,
                    unavailable: Vec::new(),
                })),
            },
            binding_epoch: Ok(GROUP_BINDING_EPOCH),
        }));
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::Fatal);
}

#[test]
fn receipt_keeps_failed_group_save_payload() -> TestResult {
    let mut receipts = super::receipts([failed_save()]);
    let receipt = receipts.pop().ok_or("one tab report must be drained")?;
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::KnownFailure);
    assert!(format!("{receipt:?}").contains("settings.json"));
    match &receipt.outcome {
        WorkspaceTabOutcome::Group(operation) => {
            let report = operation
                .outcome
                .as_ref()
                .map_err(|_| "admission must succeed")?;
            assert!(matches!(report.attempts[0].outcome, SaveOutcome::Failed(_)));
        }
        _ => return Err("group outcome was not retained".into()),
    }
    Ok(())
}

fn failed_save() -> WorkspaceTabOutcome {
    WorkspaceTabOutcome::Group(WorkspaceOperation {
        outcome: Ok(WorkspaceSaveReport {
            attempts: vec![SaveAttempt {
                stage: SaveStage::SettingsWrite,
                outcome: SaveOutcome::Failed(SaveFailure::Io {
                    path: "settings.json".into(),
                    source: std::io::Error::other("write failed"),
                }),
            }],
        }),
        binding_epoch: Ok(GROUP_BINDING_EPOCH),
    })
}

#[test]
fn receipt_keeps_epoch_fault_and_epoch_failure_is_fatal_first() -> TestResult {
    let outcome = WorkspaceTabOutcome::Selection(WorkspaceOperation {
        outcome: DocumentSelectionReport {
            outcome: DocumentSelectionOutcome::OpenedText,
            append_save: None,
            unavailable: Vec::new(),
        },
        binding_epoch: Err(WorkspaceOwnerFault::EpochOverflow),
    });
    let mut receipts = super::receipts([outcome]);
    let receipt = receipts.pop().ok_or("one tab report must be drained")?;
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::Fatal);
    assert!(format!("{receipt:?}").contains("EpochOverflow"));
    match &receipt.outcome {
        WorkspaceTabOutcome::Selection(operation) => assert!(matches!(
            operation.binding_epoch,
            Err(WorkspaceOwnerFault::EpochOverflow)
        )),
        _ => return Err("selection outcome was not retained".into()),
    }
    Ok(())
}

#[test]
fn receipt_keeps_membership_payload() -> TestResult {
    let outcome = WorkspaceTabOutcome::Membership(WorkspaceOperation {
        outcome: GroupDocumentAddReport {
            to_open: vec![PathBuf::from("open.md")],
            save_before_open: Ok(WorkspaceSaveReport { attempts: vec![] }),
            first: None,
            enqueued: vec![PathBuf::from("queued.md")],
        },
        binding_epoch: Ok(5),
    });
    let mut receipts = super::receipts([outcome]);
    let receipt = receipts.pop().ok_or("one tab report must be drained")?;
    assert_eq!(receipt.severity(), WorkspaceReportSeverity::Observed);
    match &receipt.outcome {
        WorkspaceTabOutcome::Membership(operation) => {
            assert_eq!(operation.binding_epoch, Ok(5));
            assert_eq!(operation.outcome.to_open, [PathBuf::from("open.md")]);
            assert_eq!(operation.outcome.enqueued, [PathBuf::from("queued.md")]);
            assert!(operation.outcome.save_before_open.is_ok());
        }
        _ => return Err("membership outcome was not retained".into()),
    }
    Ok(())
}

#[test]
fn receipt_keeps_restore_none_and_report_payloads() {
    let none = WorkspaceTabOutcome::Restore(WorkspaceOperation {
        outcome: None,
        binding_epoch: Ok(RESTORE_BINDING_EPOCH),
    });
    let report = restore_report();
    let drained = super::receipts([none, report]);
    assert_eq!(drained[0].severity(), WorkspaceReportSeverity::Observed);
    assert_eq!(drained[1].severity(), WorkspaceReportSeverity::Observed);
    assert!(matches!(
        &drained[0].outcome,
        WorkspaceTabOutcome::Restore(operation) if operation.outcome.is_none()
    ));
    assert!(matches!(
        &drained[1].outcome,
        WorkspaceTabOutcome::Restore(operation)
            if operation.outcome.as_ref().is_some_and(|report|
                report.path == std::path::Path::new("restored.md") && report.final_save.is_ok())
    ));
}

fn restore_report() -> WorkspaceTabOutcome {
    WorkspaceTabOutcome::Restore(WorkspaceOperation {
        outcome: Some(DirectDocumentRestoreReport {
            path: "restored.md".into(),
            saved_pin: false,
            selection: DocumentSelectionReport {
                outcome: DocumentSelectionOutcome::OpenedText,
                append_save: None,
                unavailable: Vec::new(),
            },
            final_save: Ok(WorkspaceSaveReport { attempts: vec![] }),
        }),
        binding_epoch: Ok(RESTORE_BINDING_EPOCH),
    })
}
