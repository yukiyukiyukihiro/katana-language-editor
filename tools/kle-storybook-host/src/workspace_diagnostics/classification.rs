use super::{
    WorkspaceReportSeverity, close_disposition, creation_disposition, known,
    membership_disposition, optional_restore_disposition, pin_disposition, with_epoch,
};
use crate::WorkspaceTabOutcome::{DeliveryFault, Fault, GroupAuthorizationFault};
use crate::{
    DocumentAdmissionError, DocumentSelectionReport, WorkspaceOperation, WorkspaceSaveReport,
    WorkspaceTabOutcome,
};

pub(super) fn classify(outcome: &WorkspaceTabOutcome) -> WorkspaceReportSeverity {
    match outcome {
        Fault(_) | GroupAuthorizationFault(_) | DeliveryFault(_) => WorkspaceReportSeverity::Fatal,
        WorkspaceTabOutcome::Rejected(_)
        | WorkspaceTabOutcome::GroupQueueRejected(_)
        | WorkspaceTabOutcome::DragRevoked => WorkspaceReportSeverity::KnownFailure,
        WorkspaceTabOutcome::Unchanged
        | WorkspaceTabOutcome::GroupQueued(_)
        | WorkspaceTabOutcome::SelectionQueued(_)
        | WorkspaceTabOutcome::PinQueued(_)
        | WorkspaceTabOutcome::CloseQueued(_)
        | WorkspaceTabOutcome::BulkCloseQueued(_)
        | WorkspaceTabOutcome::RestoreQueued
        | WorkspaceTabOutcome::CreationQueued(_)
        | WorkspaceTabOutcome::MembershipQueued { .. }
        | WorkspaceTabOutcome::MembershipRemovalQueued(_)
        | WorkspaceTabOutcome::DragStarted
        | WorkspaceTabOutcome::DragCancelled
        | WorkspaceTabOutcome::ReorderQueued => WorkspaceReportSeverity::Observed,
        WorkspaceTabOutcome::ReorderReport(op) => with_epoch(op, reorder_disposition),
        WorkspaceTabOutcome::Selection(op) => selection_severity(op),
        WorkspaceTabOutcome::Close(op) => with_epoch(op, close_with_reselection),
        WorkspaceTabOutcome::Pin(op) => with_epoch(op, pin_disposition),
        WorkspaceTabOutcome::Group(op) => with_epoch(op, group_disposition),
        WorkspaceTabOutcome::Restore(op) => with_epoch(op, optional_restore_disposition),
        WorkspaceTabOutcome::Membership(op) => with_epoch(op, membership_disposition),
        WorkspaceTabOutcome::Creation(op) => with_epoch(op, creation_disposition),
    }
}

fn reorder_disposition(
    result: &Result<crate::DocumentReorderReport, crate::TextReorderError>,
) -> WorkspaceReportSeverity {
    known(result.as_ref().map_or(true, |report| {
        report
            .persistence
            .as_ref()
            .map_or(true, WorkspaceSaveReport::has_failed)
    }))
}

fn selection_severity(
    operation: &WorkspaceOperation<DocumentSelectionReport>,
) -> WorkspaceReportSeverity {
    with_epoch(operation, WorkspaceReportSeverity::from_selection)
}

fn close_with_reselection(report: &crate::WorkspaceCloseReport) -> WorkspaceReportSeverity {
    match report
        .reselected_active
        .as_deref()
        .map(WorkspaceReportSeverity::from_selection)
    {
        Some(
            severity @ (WorkspaceReportSeverity::Fatal | WorkspaceReportSeverity::KnownFailure),
        ) => severity,
        _ => close_disposition(report),
    }
}

fn group_disposition(
    result: &Result<WorkspaceSaveReport, DocumentAdmissionError>,
) -> WorkspaceReportSeverity {
    known(
        result
            .as_ref()
            .map_or(true, WorkspaceSaveReport::has_failed),
    )
}
