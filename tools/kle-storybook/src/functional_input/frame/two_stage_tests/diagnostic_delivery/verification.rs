use super::TestResult;
use crate::host_types_runtime::host_workspace::diagnostics::{
    DeliveryPhase, DiagnosticRecord, Disposition, PrimaryFailure,
};
use crate::root_runtime::{AdapterFailure, AppDomainError, StorybookRootError};
use std::{error::Error, sync::Arc};

pub(super) fn failure(terminal: &StorybookRootError, frame_number: u64) -> TestResult {
    assert_primary_pass_error(terminal)?;
    assert_callback_delivery(terminal, frame_number)
}

fn assert_primary_pass_error(terminal: &StorybookRootError) -> TestResult {
    let PrimaryFailure::Domain(AppDomainError::RootPasses(failure)) = &terminal.0.primary else {
        return Err("pass failure is not primary".into());
    };
    assert_eq!((failure.recorded(), failure.completed()), (2, 2));
    let [(1, AppDomainError::WorkspaceAdapter(AdapterFailure::Retain(raw)))] = failure.errors()
    else {
        return Err("missing actual pass error".into());
    };
    assert!(matches!(
        raw.raw(),
        katana_language_editor_egui::EguiTextCommandSurfaceEditorError::Binding(
            katana_language_editor_egui::HostProjectionBindingError::Frame(
                katana_language_editor_egui::KucRootBindingError::Render(_)
            )
        )
    ));
    let source = failure.source().ok_or("missing pass source")?;
    assert!(std::ptr::eq(
        source
            .downcast_ref::<AppDomainError>()
            .ok_or("wrong source")?,
        &failure.errors()[0].1
    ));
    Ok(())
}

fn assert_callback_delivery(terminal: &StorybookRootError, frame_number: u64) -> TestResult {
    let boundary = &terminal.0.boundary;
    assert_eq!(boundary.acked_prefix, 0);
    let sample = boundary
        .samples
        .first()
        .ok_or("missing actual callback record")?;
    assert!(
        matches!(&sample.record, DiagnosticRecord::TabEffect { frame, .. } if *frame == frame_number)
    );
    assert_eq!(sample.disposition, Disposition::Observed);
    let secondary = terminal
        .0
        .secondary_delivery
        .as_ref()
        .ok_or("missing write failure")?;
    assert_eq!(secondary.phase, DeliveryPhase::Write);
    assert!(secondary.source.raw_os_error().is_some());
    assert!(Arc::ptr_eq(sample, &secondary.sample));
    Ok(())
}
