use crate::{
    DirectDocumentRestoreReport, DocumentSelectionOutcome, DocumentSelectionReport,
    WorkspaceCloseOutcome, WorkspaceCloseReport, WorkspaceOperation, WorkspacePinReport,
    WorkspaceSaveReport, WorkspaceTabLog, WorkspaceTabOutcome,
};
use std::fmt;

mod bulk_close;
mod classification;
mod group_reports;
use classification::classify;
use group_reports::{creation_disposition, membership_disposition};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceReportSeverity {
    Observed,
    KnownFailure,
    Fatal,
}

#[derive(Debug)]
pub enum TabReorderReceipt<'a> {
    Started,
    Queued,
    Applied(&'a WorkspaceOperation<Result<crate::DocumentReorderReport, crate::TextReorderError>>),
}

pub struct WorkspaceReportReceipt {
    severity: WorkspaceReportSeverity,
    outcome: WorkspaceTabOutcome,
}

impl WorkspaceReportReceipt {
    pub fn from_outcome(outcome: WorkspaceTabOutcome) -> Self {
        Self {
            severity: classify(&outcome),
            outcome,
        }
    }

    pub fn severity(&self) -> WorkspaceReportSeverity {
        self.severity
    }

    pub fn tab_reorder(&self) -> Option<TabReorderReceipt<'_>> {
        match &self.outcome {
            WorkspaceTabOutcome::DragStarted => Some(TabReorderReceipt::Started),
            WorkspaceTabOutcome::ReorderQueued => Some(TabReorderReceipt::Queued),
            WorkspaceTabOutcome::ReorderReport(operation) => {
                Some(TabReorderReceipt::Applied(operation))
            }
            _ => None,
        }
    }

    pub fn queued_collapse_key(&self) -> Option<&str> {
        match &self.outcome {
            WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::ToggleCollapse {
                id,
            }) => Some(id),
            _ => None,
        }
    }

    pub fn group_save_outcome(
        &self,
    ) -> Option<&WorkspaceOperation<Result<WorkspaceSaveReport, crate::DocumentAdmissionError>>>
    {
        match &self.outcome {
            WorkspaceTabOutcome::Group(operation) => Some(operation),
            _ => None,
        }
    }
}

impl fmt::Debug for WorkspaceReportReceipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WorkspaceReportReceipt")
            .field("severity", &self.severity)
            .field("outcome", &self.outcome)
            .finish()
    }
}

pub struct WorkspaceReportLog(WorkspaceTabLog);

impl WorkspaceReportLog {
    pub(crate) fn new(log: WorkspaceTabLog) -> Self {
        Self(log)
    }

    pub fn drain(&self) -> Vec<WorkspaceReportReceipt> {
        receipts(self.0.drain())
    }
}

fn receipts(
    outcomes: impl IntoIterator<Item = WorkspaceTabOutcome>,
) -> Vec<WorkspaceReportReceipt> {
    outcomes
        .into_iter()
        .map(WorkspaceReportReceipt::from_outcome)
        .collect()
}

fn with_epoch<T, F>(operation: &WorkspaceOperation<T>, disposition: F) -> WorkspaceReportSeverity
where
    F: FnOnce(&T) -> WorkspaceReportSeverity,
{
    if operation.binding_epoch.is_err() {
        WorkspaceReportSeverity::Fatal
    } else {
        disposition(&operation.outcome)
    }
}

fn optional_restore_disposition(
    report: &Option<DirectDocumentRestoreReport>,
) -> WorkspaceReportSeverity {
    report
        .as_ref()
        .map_or(WorkspaceReportSeverity::Observed, restore_disposition)
}

fn restore_disposition(report: &DirectDocumentRestoreReport) -> WorkspaceReportSeverity {
    let selection = WorkspaceReportSeverity::from_selection(&report.selection);
    if selection == WorkspaceReportSeverity::Fatal {
        return selection;
    }
    known(
        selection == WorkspaceReportSeverity::KnownFailure
            || report
                .final_save
                .as_ref()
                .map_or(true, WorkspaceSaveReport::has_failed),
    )
}

impl WorkspaceReportSeverity {
    pub fn from_selection(selection: &DocumentSelectionReport) -> Self {
        if matches!(
            selection.outcome,
            DocumentSelectionOutcome::InternalFailure(_)
        ) {
            return WorkspaceReportSeverity::Fatal;
        }
        known(
            matches!(
                selection.outcome,
                DocumentSelectionOutcome::RetainedUnloaded(_)
                    | DocumentSelectionOutcome::ForegroundLoadFailed(_)
            ) || !selection.unavailable.is_empty()
                || selection.append_save.as_ref().is_some_and(|save| {
                    save.as_ref().map_or(true, WorkspaceSaveReport::has_failed)
                }),
        )
    }
}

fn close_disposition(report: &WorkspaceCloseReport) -> WorkspaceReportSeverity {
    let failed = matches!(
        report.outcome,
        WorkspaceCloseOutcome::PendingConfirmation { .. }
            | WorkspaceCloseOutcome::Unavailable(_)
            | WorkspaceCloseOutcome::InvalidOthersIndex
    ) || !report.unavailable.is_empty()
        || report
            .persistence
            .as_ref()
            .is_some_and(|save| save.as_ref().map_or(true, WorkspaceSaveReport::has_failed));
    known(failed)
}

fn pin_disposition(report: &WorkspacePinReport) -> WorkspaceReportSeverity {
    known(
        report.pinned.is_none()
            || report
                .persistence
                .as_ref()
                .map_or(true, WorkspaceSaveReport::has_failed),
    )
}

fn known(failed: bool) -> WorkspaceReportSeverity {
    if failed {
        WorkspaceReportSeverity::KnownFailure
    } else {
        WorkspaceReportSeverity::Observed
    }
}

#[cfg(test)]
#[path = "workspace_diagnostics_tests.rs"]
mod tests;
