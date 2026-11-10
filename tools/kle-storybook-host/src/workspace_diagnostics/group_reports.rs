use super::{WorkspaceReportSeverity, known};
use crate::{
    GroupDocumentAddReport, GroupDocumentCreateReport, InlineRenameDelivery, WorkspaceSaveReport,
};

pub(super) fn creation_disposition(report: &GroupDocumentCreateReport) -> WorkspaceReportSeverity {
    let dispatch = membership_disposition(&report.dispatch);
    if dispatch == WorkspaceReportSeverity::Fatal {
        return dispatch;
    }
    /* WHY: 作成できてもrename開始は未配送なので、完全成功へ昇格しない。 */
    match report.inline_rename {
        InlineRenameDelivery::Undelivered { .. } => WorkspaceReportSeverity::KnownFailure,
    }
}

pub(super) fn membership_disposition(report: &GroupDocumentAddReport) -> WorkspaceReportSeverity {
    let selection = report.first.as_ref().map_or(
        WorkspaceReportSeverity::Observed,
        WorkspaceReportSeverity::from_selection,
    );
    if selection == WorkspaceReportSeverity::Fatal {
        return selection;
    }
    known(
        selection == WorkspaceReportSeverity::KnownFailure
            || report
                .save_before_open
                .as_ref()
                .map_or(true, WorkspaceSaveReport::has_failed),
    )
}
