use super::*;
use crate::{DocumentSelectionError, SaveSkip, UnavailableDocumentEffect};

const SELECTION_CASE_COUNT: usize = 4;
const SAVE_CASE_COUNT: usize = 3;

#[test]
fn standalone_and_receipt_selection_share_all_severities() {
    for (outcome, expected) in selection_cases() {
        assert_selection_severity(selection(outcome), expected);
    }
}

fn selection_cases() -> [(DocumentSelectionOutcome, WorkspaceReportSeverity); SELECTION_CASE_COUNT]
{
    [
        (
            DocumentSelectionOutcome::OpenedText,
            WorkspaceReportSeverity::Observed,
        ),
        (
            DocumentSelectionOutcome::InternalFailure(invalid_slot()),
            WorkspaceReportSeverity::Fatal,
        ),
        (
            DocumentSelectionOutcome::RetainedUnloaded(invalid_slot()),
            WorkspaceReportSeverity::KnownFailure,
        ),
        (
            DocumentSelectionOutcome::ForegroundLoadFailed(invalid_slot()),
            WorkspaceReportSeverity::KnownFailure,
        ),
    ]
}

fn invalid_slot() -> DocumentSelectionError {
    DocumentSelectionError::InvalidSlot { slot: 0, len: 0 }
}

fn selection(outcome: DocumentSelectionOutcome) -> DocumentSelectionReport {
    DocumentSelectionReport {
        outcome,
        append_save: None,
        unavailable: Vec::new(),
    }
}

fn assert_selection_severity(report: DocumentSelectionReport, expected: WorkspaceReportSeverity) {
    assert_eq!(WorkspaceReportSeverity::from_selection(&report), expected);
    let receipt =
        WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::Selection(WorkspaceOperation {
            outcome: report,
            binding_epoch: Ok(0),
        }));
    assert_eq!(receipt.severity(), expected);
}

#[test]
fn append_save_failure_remains_known_failure_in_both_routes() {
    let mut report = selection(DocumentSelectionOutcome::OpenedText);
    report.append_save = Some(Ok(WorkspaceSaveReport {
        attempts: vec![SaveAttempt {
            stage: SaveStage::SettingsWrite,
            outcome: failed_save(),
        }],
    }));
    assert_selection_severity(report, WorkspaceReportSeverity::KnownFailure);
}

#[test]
fn unavailable_effect_remains_known_failure_in_both_routes() {
    let mut report = selection(DocumentSelectionOutcome::OpenedText);
    report.unavailable.push(UnavailableDocumentEffect::Preview);
    assert_selection_severity(report, WorkspaceReportSeverity::KnownFailure);
}

#[test]
fn empty_save_report_has_no_failed_attempt() {
    assert!(!WorkspaceSaveReport::default().has_failed());
}

#[test]
fn save_failure_predicate_and_receipt_keep_success_skip_failure_distinct() {
    for (outcome, expected) in save_cases() {
        let report = WorkspaceSaveReport {
            attempts: vec![SaveAttempt {
                stage: SaveStage::SettingsWrite,
                outcome,
            }],
        };
        assert_eq!(
            report.has_failed(),
            expected == WorkspaceReportSeverity::KnownFailure
        );
        let receipt =
            WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::Group(WorkspaceOperation {
                outcome: Ok(report),
                binding_epoch: Ok(0),
            }));
        assert_eq!(receipt.severity(), expected);
    }
}

fn save_cases() -> [(SaveOutcome, WorkspaceReportSeverity); SAVE_CASE_COUNT] {
    [
        (SaveOutcome::Succeeded, WorkspaceReportSeverity::Observed),
        (
            SaveOutcome::Skipped(SaveSkip::PriorFailure),
            WorkspaceReportSeverity::Observed,
        ),
        (failed_save(), WorkspaceReportSeverity::KnownFailure),
    ]
}

fn failed_save() -> SaveOutcome {
    SaveOutcome::Failed(SaveFailure::Io {
        path: "settings.json".into(),
        source: std::io::Error::other("write failed"),
    })
}
