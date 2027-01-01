use super::{Fixture, TestResult};
use kle_storybook_host::SaveOutcome;

const IDLE_FRAME_COUNT: usize = 64;
const POST_FAILURE_IDLE_FRAME_COUNT: usize = 8;

#[test]
fn idle_frames_keep_one_full_typed_empty_sample_and_count_without_activity_growth() -> TestResult {
    let mut fixture = Fixture::new()?;
    let context = egui::Context::default();
    for _ in 0..IDLE_FRAME_COUNT {
        fixture.frame(&context, false)?;
    }
    assert_idle_report(&fixture)
}

fn assert_idle_report(fixture: &Fixture) -> TestResult {
    let reports = &fixture
        .app
        .host
        .workspace
        .as_ref()
        .ok_or("workspace")?
        .reports;
    assert_eq!(reports.claimed_count, IDLE_FRAME_COUNT);
    assert_eq!(reports.empty_count, IDLE_FRAME_COUNT);
    assert_eq!(fixture.app.host.diagnostics.pending_len(), 0);
    assert_idle_delivery(fixture);
    let last = reports.last_empty.as_ref().ok_or("last empty")?;
    let operation = last.operation.as_ref().map_err(|error| *error)?;
    assert!(operation.outcome.popped.is_none());
    assert!(operation.outcome.selection.is_none());
    assert!(!operation.outcome.repaint_required);
    assert!(operation.binding_epoch.is_ok());
    Ok(())
}

fn assert_idle_delivery(fixture: &Fixture) {
    use crate::host_types_runtime::host_workspace::diagnostics::DiagnosticRecord;
    assert_eq!(fixture.app.host.diagnostics.delivered_count(), 1);
    assert!(
        fixture
            .app
            .host
            .diagnostics
            .delivered()
            .iter()
            .all(|sample| matches!(sample.record, DiagnosticRecord::Bootstrap(_)))
    );
}

#[test]
fn operation_failure_survives_idle_and_explicit_drain_returns_full_typed_result() -> TestResult {
    let mut fixture = Fixture::new()?;
    fixture.enqueue(&[1, 2])?;
    collide_settings(&fixture)?;
    let context = egui::Context::default();
    fixture.frame(&context, false)?;
    for _ in 0..POST_FAILURE_IDLE_FRAME_COUNT {
        fixture.frame(&context, false)?;
    }
    assert_retained_activity(&fixture)
}

fn assert_retained_activity(fixture: &Fixture) -> TestResult {
    let reports = &fixture
        .app
        .host
        .workspace
        .as_ref()
        .ok_or("workspace")?
        .reports;
    let samples = fixture.poll_samples()?;
    assert_eq!(
        samples
            .iter()
            .filter(|report| report.repaint_requested)
            .count(),
        1
    );
    assert_eq!(reports.empty_count, POST_FAILURE_IDLE_FRAME_COUNT);
    let report = retained_failed_poll(fixture)?;
    assert_failed_report(
        report.operation.as_ref().map_err(|error| *error)?,
        &fixture.paths[2],
    )?;
    assert_eq!(fixture.app.host.diagnostics.delivered_count(), 2);
    assert_eq!(fixture.app.host.diagnostics.pending_len(), 0);
    assert!(reports.last_empty.is_some());
    Ok(())
}

fn retained_failed_poll(
    fixture: &Fixture,
) -> TestResult<&crate::host_types_runtime::host_workspace::WorkspacePollReport> {
    use crate::host_types_runtime::host_workspace::diagnostics::DiagnosticRecord;
    let sample = fixture
        .app
        .host
        .diagnostics
        .latest_failure()
        .ok_or("retained activity")?;
    match &sample.record {
        DiagnosticRecord::Poll(report) => Ok(report),
        _ => Err("expected failed poll".into()),
    }
}

fn collide_settings(fixture: &Fixture) -> TestResult {
    let settings = fixture.directory.path().join("settings.json");
    std::fs::rename(&settings, fixture.directory.path().join("settings.saved"))?;
    std::fs::create_dir(&settings)?;
    Ok(())
}

fn assert_failed_report(
    operation: &kle_storybook_host::WorkspaceOperation<
        kle_storybook_host::PendingDocumentOpenReport,
    >,
    path: &std::path::Path,
) -> TestResult {
    assert_eq!(operation.outcome.popped.as_deref(), Some(path));
    let selection = operation.outcome.selection.as_ref().ok_or("selection")?;
    let save = selection
        .append_save
        .as_ref()
        .ok_or("append save")?
        .as_ref()
        .map_err(Clone::clone)?;
    assert!(
        save.attempts
            .iter()
            .any(|attempt| matches!(attempt.outcome, SaveOutcome::Failed(_)))
    );
    let settings = path
        .parent()
        .ok_or("document parent")?
        .join("settings.json");
    assert!(save.attempts.iter().any(|attempt| {
        attempt.stage == kle_storybook_host::SaveStage::SettingsWrite
            && matches!(&attempt.outcome, SaveOutcome::Failed(
                kle_storybook_host::SaveFailure::Io { path, .. }) if path == &settings)
    }));
    Ok(())
}
