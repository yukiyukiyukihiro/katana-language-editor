use super::support::{Case, TestResult};
use crate::WorkspaceTabOutcome;
use katana_ui_core::egui::text_command_surface::TabStripTabPlacement;
use std::path::PathBuf;

type ReorderOperation =
    crate::WorkspaceOperation<Result<crate::DocumentReorderReport, crate::TextReorderError>>;

#[test]
fn save_failure_is_retained_in_reorder_report() -> TestResult {
    let mut case = Case::new()?;
    let mut port = case.issue()?;
    port.start(1)?;
    port.finish(2, Some(TabStripTabPlacement::EndOfStrip))?;
    let (backup, original) = block_settings(&case)?;
    let result = case.owner.borrow_mut().apply_pending_tab_action()?;
    match result {
        Some(WorkspaceTabOutcome::ReorderReport(report)) => {
            assert_failed_report(report)?;
        }
        _ => return Err("missing reorder report".into()),
    }
    assert!(case.settings.is_dir());
    assert_eq!(std::fs::read(backup)?, original);
    assert_failed_model(&case)?;
    assert!(
        case.owner
            .borrow_mut()
            .apply_pending_tab_action()?
            .is_none()
    );
    Ok(())
}

fn block_settings(case: &Case) -> TestResult<(PathBuf, Vec<u8>)> {
    let original = std::fs::read(&case.settings)?;
    let backup = case.settings.with_extension("before.json");
    std::fs::rename(&case.settings, &backup)?;
    std::fs::create_dir(&case.settings)?;
    Ok((backup, original))
}

fn assert_failed_report(report: ReorderOperation) -> TestResult {
    assert!(report.binding_epoch.is_ok());
    let model = report
        .outcome
        .as_ref()
        .map_err(|error| format!("model: {error:?}"))?;
    assert_eq!(
        model.model_outcome,
        crate::TextReorderOutcome::MoveProcessed
    );
    assert!(
        model
            .persistence
            .as_ref()
            .map_or(true, crate::WorkspaceSaveReport::has_failed)
    );
    let receipt =
        crate::WorkspaceReportReceipt::from_outcome(WorkspaceTabOutcome::ReorderReport(report));
    assert_eq!(
        receipt.severity(),
        crate::WorkspaceReportSeverity::KnownFailure
    );
    Ok(())
}

fn assert_failed_model(case: &Case) -> TestResult {
    let paths: Vec<_> = case
        .owner
        .borrow()
        .view()
        .documents
        .into_iter()
        .map(|document| document.path)
        .collect();
    let expected = ["missing.md", "b.md", "a.md"].map(|name| case._directory.path().join(name));
    assert_eq!(paths, expected);
    assert_eq!(std::fs::read_to_string(&case.path)?, "file 0\n");
    assert_eq!(std::fs::read_to_string(&expected[1])?, "file 2\n");
    Ok(())
}
