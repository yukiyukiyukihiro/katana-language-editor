use super::record::{DiagnosticRecord, Disposition};
use kle_storybook_host::{
    BootstrapEvent, BootstrapLoad, BootstrapParse, WorkspaceDialogOutcome, WorkspaceEffectOutcome,
    WorkspaceReportSeverity, WorkspaceSaveReport,
};

pub(super) fn classify(record: &DiagnosticRecord) -> Disposition {
    match record {
        DiagnosticRecord::Effect { outcome, .. } => effect_disposition(outcome),
        DiagnosticRecord::TabEffect { receipt, .. } => disposition(receipt.severity()),
        DiagnosticRecord::Bootstrap(report) => known(report.events.iter().any(bootstrap_failure)),
        DiagnosticRecord::Poll(report) => poll_disposition(report),
        DiagnosticRecord::DialogEffect { outcome, .. } => dialog_disposition(outcome),
    }
}

fn dialog_disposition(outcome: &WorkspaceDialogOutcome) -> Disposition {
    match outcome {
        WorkspaceDialogOutcome::Selection(operation) if operation.binding_epoch.is_err() => {
            Disposition::Fatal
        }
        WorkspaceDialogOutcome::Selection(operation) => selection_disposition(&operation.outcome),
        WorkspaceDialogOutcome::MissingFilename => Disposition::KnownFailure,
        WorkspaceDialogOutcome::Updated | WorkspaceDialogOutcome::Closed => Disposition::Observed,
    }
}

fn effect_disposition(outcome: &WorkspaceEffectOutcome) -> Disposition {
    match outcome {
        WorkspaceEffectOutcome::Fault(_) => Disposition::Fatal,
        WorkspaceEffectOutcome::Applied => Disposition::Observed,
        WorkspaceEffectOutcome::Rejected(_) | WorkspaceEffectOutcome::OperationRejected(_) => {
            Disposition::KnownFailure
        }
    }
}

fn poll_disposition(report: &super::super::reports::WorkspacePollReport) -> Disposition {
    match &report.operation {
        Err(_) => Disposition::Fatal,
        Ok(operation) if operation.binding_epoch.is_err() => Disposition::Fatal,
        Ok(operation) => operation
            .outcome
            .selection
            .as_ref()
            .map_or(Disposition::Observed, selection_disposition),
    }
}

pub(super) fn selection_disposition(
    selection: &kle_storybook_host::DocumentSelectionReport,
) -> Disposition {
    disposition(WorkspaceReportSeverity::from_selection(selection))
}

fn disposition(severity: WorkspaceReportSeverity) -> Disposition {
    match severity {
        WorkspaceReportSeverity::Observed => Disposition::Observed,
        WorkspaceReportSeverity::KnownFailure => Disposition::KnownFailure,
        WorkspaceReportSeverity::Fatal => Disposition::Fatal,
    }
}

pub(super) fn known(failed: bool) -> Disposition {
    if failed {
        Disposition::KnownFailure
    } else {
        Disposition::Observed
    }
}

pub(super) fn save_failure(report: &WorkspaceSaveReport) -> bool {
    report.has_failed()
}

fn bootstrap_failure(event: &BootstrapEvent) -> bool {
    match event {
        BootstrapEvent::StateRead { result, .. } => result.is_err(),
        BootstrapEvent::Parse(BootstrapParse::Invalid { .. }) => true,
        BootstrapEvent::CacheMigration(report)
        | BootstrapEvent::RegistrationSave(report)
        | BootstrapEvent::FinalSave(report) => save_failure(report),
        BootstrapEvent::Record {
            outcome: BootstrapLoad::Skipped(_),
            ..
        } => true,
        BootstrapEvent::Source(_)
        | BootstrapEvent::Parse(_)
        | BootstrapEvent::Exists { .. }
        | BootstrapEvent::GroupsPruned
        | BootstrapEvent::CandidateActive(_)
        | BootstrapEvent::Record { .. }
        | BootstrapEvent::FinalActive(_)
        | BootstrapEvent::Undelivered(_)
        | BootstrapEvent::OwnerSeeded => false,
    }
}
