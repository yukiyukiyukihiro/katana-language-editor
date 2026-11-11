use super::{Fixture, TestResult};
use crate::root_runtime::{AdapterFailure, AppDomainError, StorybookRootError};
use std::{error::Error, sync::Arc};

pub(super) fn assert_sticky(fixture: &mut Fixture, terminal: &StorybookRootError) -> TestResult {
    std::fs::write(fixture.root.join("third.md"), "third")?;
    std::fs::write(fixture.root.join("fourth.md"), "fourth")?;
    let operation = fixture.owner.try_borrow_mut()?.create_group_and_open(
        "pending".into(),
        "#445566".into(),
        vec![
            fixture.root.join("third.md"),
            fixture.root.join("fourth.md"),
        ],
    )?;
    operation.binding_epoch?;
    operation.outcome.dispatch.save_before_open?;
    let pending = fixture.owner.try_borrow()?.view().pending;
    assert!(!pending.is_empty());
    let next = fixture
        .host
        .input_events(Vec::new())
        .err()
        .ok_or("next input accepted")?;
    let crate::functional_input::InputFailure::Run(
        crate::functional_run::FunctionalRunError::Host(next),
    ) = next
    else {
        return Err("next input returned wrong error".into());
    };
    assert!(Arc::ptr_eq(&terminal.0, &next.0));
    assert_eq!(fixture.owner.try_borrow()?.view().pending, pending);
    Ok(())
}

pub(super) fn assert_pass_failure(error: &StorybookRootError) -> TestResult {
    use crate::host_types_runtime::host_workspace::diagnostics::PrimaryFailure;
    let PrimaryFailure::Domain(AppDomainError::RootPasses(failure)) = &error.0.primary else {
        return Err("wrong terminal primary".into());
    };
    assert_pass_indices(error)?;
    for (_, cause) in failure.errors() {
        assert_render_cause(cause)?;
    }
    let source = failure.source().ok_or("missing source")?;
    let source = source
        .downcast_ref::<AppDomainError>()
        .ok_or("wrong source type")?;
    assert!(std::ptr::eq(source, &failure.errors()[0].1));
    Ok(())
}

fn assert_pass_indices(error: &StorybookRootError) -> TestResult {
    use crate::host_types_runtime::host_workspace::diagnostics::PrimaryFailure;
    let PrimaryFailure::Domain(AppDomainError::RootPasses(failure)) = &error.0.primary else {
        return Err("wrong terminal primary".into());
    };
    assert_eq!((failure.recorded(), failure.completed()), (2, 2));
    assert_eq!(
        failure.errors().iter().map(|(i, _)| *i).collect::<Vec<_>>(),
        [0, 1]
    );
    Ok(())
}

fn assert_render_cause(cause: &AppDomainError) -> TestResult {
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
    Ok(())
}
