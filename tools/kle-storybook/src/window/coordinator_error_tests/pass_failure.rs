use super::TestResult;
use crate::host_types::StorybookHost;
use crate::host_types_runtime::host_workspace::diagnostics::PrimaryFailure;
use crate::root_runtime::{AdapterFailure, AppDomainError, StorybookRootError};
use std::{error::Error, path::Path, sync::Arc};

pub(super) fn assert_pass_failure(error: &StorybookRootError, passes: usize) -> TestResult {
    let PrimaryFailure::Domain(AppDomainError::RootPasses(failure)) = &error.0.primary else {
        return Err("wrong terminal primary".into());
    };
    assert_eq!((failure.recorded(), failure.completed()), (passes, passes));
    assert_eq!(failure.errors().len(), passes);
    for (expected, (index, cause)) in failure.errors().iter().enumerate() {
        assert_eq!(*index, expected);
        let AppDomainError::WorkspaceAdapter(AdapterFailure::Retain(raw)) = cause else {
            return Err("wrong pass error type".into());
        };
        assert!(matches!(
            raw.raw(),
            katana_language_editor_egui::EguiTextCommandSurfaceEditorError::Binding(
                katana_language_editor_egui::HostProjectionBindingError::Frame(
                    katana_language_editor_egui::KucRootBindingError::Render(_)
                )
            )
        ));
    }
    let source = failure.source().ok_or("missing source")?;
    let source = source
        .downcast_ref::<AppDomainError>()
        .ok_or("wrong source type")?;
    assert!(std::ptr::eq(source, &failure.errors()[0].1));
    Ok(())
}

pub(super) fn assert_sticky(
    host: &mut StorybookHost,
    context: &egui::Context,
    root: &Path,
    error: &StorybookRootError,
) -> TestResult {
    std::fs::write(root.join("third.md"), "third")?;
    std::fs::write(root.join("fourth.md"), "fourth")?;
    let workspace = host.workspace.as_ref().ok_or("workspace")?;
    let operation = workspace.owner.try_borrow_mut()?.create_group_and_open(
        "pending".into(),
        "#445566".into(),
        vec![root.join("third.md"), root.join("fourth.md")],
    )?;
    operation.binding_epoch?;
    operation.outcome.dispatch.save_before_open?;
    let pending = workspace.owner.try_borrow()?.view().pending;
    assert!(!pending.is_empty());
    let next = host
        .prepare_input_frame(context)
        .err()
        .ok_or("next input accepted")?;
    let crate::functional_run::FunctionalRunError::Host(next) = next else {
        return Err("next input returned wrong error".into());
    };
    assert!(Arc::ptr_eq(&error.0, &next.0));
    let workspace = host.workspace.as_ref().ok_or("workspace")?;
    assert_eq!(workspace.owner.try_borrow()?.view().pending, pending);
    Ok(())
}
