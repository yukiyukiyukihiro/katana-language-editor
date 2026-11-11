use super::real_effects::RealEffects;
use super::{TestResult, input};
use crate::host_types::StorybookHost;
use crate::host_types_runtime::host_workspace::diagnostics::DiagnosticRecord;
use kle_storybook_host::WorkspaceEffectOutcome;
use std::fs::File;
mod artifact_assertions;
use artifact_assertions::{assert_artifact_primary, assert_import};

#[test]
fn actual_known_rejection_stays_nonfatal_across_later_host_frames_integration() -> TestResult {
    let directory = tempfile::tempdir()?;
    let workspace = crate::host_types_runtime::WorkspaceLifecycle::demo(directory.path())?;
    let sink = File::create(directory.path().join("sink.log"))?;
    let mut host = StorybookHost::with_workspace_and_diagnostic_writer(workspace, Box::new(sink))?;
    import_effects(&mut host, true)?;
    let context = egui::Context::default();
    for _ in 0..super::LONG_FRAME_COUNT {
        super::successful_frame(&mut host, &context)?;
    }
    assert_known_rejection_state(&mut host)
}

fn assert_known_rejection_state(host: &mut StorybookHost) -> TestResult {
    assert!(host.diagnostics.ensure_active().is_ok());
    assert_eq!(host.diagnostics.pending_len(), 0);
    let latest = host
        .diagnostics
        .latest_failure()
        .ok_or("known rejection retained")?;
    assert!(matches!(
        latest.record,
        DiagnosticRecord::Effect {
            outcome: WorkspaceEffectOutcome::Rejected(_),
            ..
        }
    ));
    assert!(
        host.workspace
            .as_ref()
            .ok_or("workspace")?
            .effects
            .drain()
            .is_empty()
    );
    Ok(())
}

#[test]
fn actual_applied_and_rejected_imports_survive_artifact_refusal_integration() -> TestResult {
    for reject in [false, true] {
        artifact_refusal(reject, false)?;
    }
    Ok(())
}

#[test]
fn actual_import_artifact_io_and_readonly_diagnostic_io_retain_both_causes_integration()
-> TestResult {
    for reject in [false, true] {
        artifact_refusal(reject, true)?;
    }
    Ok(())
}

fn artifact_refusal(reject: bool, readonly: bool) -> TestResult {
    let directory = tempfile::tempdir()?;
    let workspace = crate::host_types_runtime::WorkspaceLifecycle::demo(directory.path())?;
    let sink = directory.path().join("diagnostic.log");
    let mut host = StorybookHost::with_workspace_and_diagnostic_writer(
        workspace,
        Box::new(File::create(&sink)?),
    )?;
    if readonly {
        /* WHY: bootstrap配送済みworkspaceを正規constructorへ再入し、readonly sinkをshow境界で使う。 */
        let workspace = host.workspace.take().ok_or("workspace reentry")?;
        drop(host);
        host = StorybookHost::with_workspace_and_diagnostic_writer(
            workspace,
            Box::new(File::open(&sink)?),
        )?;
    }
    import_effects(&mut host, reject)?;
    let blocked = directory.path().join("artifact-file");
    std::fs::write(&blocked, b"not a directory")?;
    let error = artifact_frame(&mut host, &blocked)?;
    drop(host);
    assert_artifact_primary(&error)?;
    assert_import(&error, reject, readonly)?;
    Ok(())
}

fn import_effects(host: &mut StorybookHost, reject: bool) -> TestResult {
    let workspace = host.workspace.take().ok_or("workspace")?;
    let mut source = RealEffects::from_workspace(workspace)?;
    source.select(reject)?;
    host.workspace = Some(source.into_workspace());
    Ok(())
}

fn artifact_frame(
    host: &mut StorybookHost,
    blocked: &std::path::Path,
) -> TestResult<crate::root_runtime::StorybookRootError> {
    let context = egui::Context::default();
    let mut result = None;
    let output = context.run_ui(input(), |ui| {
        result = Some(host.show(ui, blocked, "refused", &mut |_| {}));
    });
    output.drop_without_applying_deltas();
    match result.ok_or("artifact show")? {
        Err(error) => Ok(error),
        Ok(_) => Err("artifact file unexpectedly accepted".into()),
    }
}
