use super::RealEffects;
use super::{LONG_FRAME_COUNT, TestResult};
use crate::host_types::StorybookHost;
use crate::host_types_runtime::host_workspace::diagnostics::{DiagnosticRecord, PrimaryFailure};
use std::fs::File;

#[test]
fn actual_beyond32_initial_samples_survive_first_bootstrap_write_failure_integration() -> TestResult
{
    let directory = tempfile::tempdir()?;
    let mut source = RealEffects::new(directory.path())?;
    for _ in 0..LONG_FRAME_COUNT {
        source.select(false)?;
    }
    let path = directory.path().join("readonly.log");
    std::fs::write(&path, b"sentinel")?;
    let error = match StorybookHost::with_workspace_and_diagnostic_writer(
        source.into_workspace(),
        Box::new(File::open(&path)?),
    ) {
        Err(error) => error,
        Ok(_) => return Err("readonly constructor".into()),
    };
    assert!(error.0.boundary.samples.len() > LONG_FRAME_COUNT);
    assert_eq!(error.0.boundary.acked_prefix, 0);
    assert!(matches!(
        error.0.boundary.samples[0].record,
        DiagnosticRecord::Bootstrap(_)
    ));
    assert_eq!(std::fs::read(path)?, b"sentinel");
    Ok(())
}

#[test]
fn actual_beyond32_all_ack_then_retain_borrow_failure_survives_drop_integration() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut source = RealEffects::new(directory.path())?;
    for _ in 0..LONG_FRAME_COUNT {
        source.select(false)?;
    }
    let error = retain_failure(source, directory.path())?;
    assert!(error.0.boundary.samples.len() > LONG_FRAME_COUNT);
    assert_eq!(
        error.0.boundary.acked_prefix,
        error.0.boundary.samples.len()
    );
    assert_raw_retain(&error)
}

fn retain_failure(
    source: RealEffects,
    path: &std::path::Path,
) -> super::super::TestResult<crate::root_runtime::StorybookRootError> {
    let owner = std::rc::Rc::clone(&source.workspace.owner);
    let borrowed = owner.try_borrow_mut()?;
    let sink = File::create(path.join("diagnostics.log"))?;
    let error = match StorybookHost::with_workspace_and_diagnostic_writer(
        source.into_workspace(),
        Box::new(sink),
    ) {
        Err(error) => error,
        Ok(_) => return Err("retain borrow accepted".into()),
    };
    drop(borrowed);
    drop(owner);
    Ok(error)
}

fn assert_raw_retain(error: &crate::root_runtime::StorybookRootError) -> TestResult {
    let PrimaryFailure::Domain(crate::root_runtime::AppDomainError::WorkspaceAdapter(
        crate::root_runtime::AdapterFailure::Retain(raw),
    )) = &error.0.primary
    else {
        return Err("raw retain failure".into());
    };
    assert!(matches!(
        raw.raw(),
        katana_language_editor_egui::EguiTextCommandSurfaceEditorError::Binding(
            katana_language_editor_egui::HostProjectionBindingError::Provider(
                katana_language_editor_egui::HostProjectionProviderError::Provider(
                    kle_storybook_host::WorkspaceProjectionError::OwnerBorrow
                )
            )
        )
    ));
    Ok(())
}
