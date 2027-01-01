use super::writer::Counts;
use crate::host_types_runtime::host_workspace::diagnostics::{
    DeliveryPhase, DiagnosticRecord, Disposition, PrimaryFailure,
};
use crate::root_runtime::{AdapterFailure, AppDomainError, StorybookRootError};
use std::{error::Error, sync::Arc};

pub(super) fn host_failure(
    app: &crate::window::StorybookWindowApp,
) -> Result<StorybookRootError, Box<dyn Error>> {
    let slot = app
        .lifecycle_error
        .lock()
        .map_err(|_| "lifecycle error slot")?;
    let Some(crate::window::WindowLifecycleFailure::Host(error)) = slot.as_ref() else {
        return Err("missing native host failure".into());
    };
    Ok(error.clone())
}

pub(super) fn failure(
    terminal: &StorybookRootError,
    counts: &Counts,
    action_frame: u64,
) -> Result<(), Box<dyn Error>> {
    pass_failure(terminal)?;
    let sample = terminal
        .0
        .boundary
        .samples
        .first()
        .ok_or("missing effect sample")?;
    assert!(matches!(
        &sample.record,
        DiagnosticRecord::TabEffect { frame, .. } if *frame == action_frame
    ));
    assert_eq!(sample.disposition, Disposition::Observed);
    let secondary = terminal
        .0
        .secondary_delivery
        .as_ref()
        .ok_or("missing delivery failure")?;
    assert_eq!(secondary.phase, DeliveryPhase::Write);
    assert!(secondary.source.raw_os_error().is_some());
    assert!(Arc::ptr_eq(sample, &secondary.sample));
    assert!(counts.writes.get() > 0);
    Ok(())
}

fn pass_failure(terminal: &StorybookRootError) -> Result<(), Box<dyn Error>> {
    let PrimaryFailure::Domain(AppDomainError::RootPasses(passes)) = &terminal.0.primary else {
        return Err("render pass failure is not primary".into());
    };
    assert_eq!((passes.recorded(), passes.completed()), (2, 2));
    let [(1, cause)] = passes.errors() else {
        return Err("missing actual render pass error".into());
    };
    render_cause(cause)?;
    let source = passes.source().ok_or("missing pass source")?;
    assert!(std::ptr::eq(
        source
            .downcast_ref::<AppDomainError>()
            .ok_or("wrong source")?,
        cause
    ));
    Ok(())
}

fn render_cause(cause: &AppDomainError) -> Result<(), Box<dyn Error>> {
    let AppDomainError::WorkspaceAdapter(AdapterFailure::Retain(raw)) = cause else {
        return Err("missing original render error".into());
    };
    assert!(matches!(
        raw.raw(),
        katana_language_editor_egui::EguiTextCommandSurfaceEditorError::Binding(
            katana_language_editor_egui::HostProjectionBindingError::Frame(
                katana_language_editor_egui::KucRootBindingError::Render(_)
            )
        )
    ));
    Ok(())
}
