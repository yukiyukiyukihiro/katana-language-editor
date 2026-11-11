use super::FailureResultExt;
use super::TestResult;
use crate::host_types_runtime::host_workspace::diagnostics::WorkspaceDiagnosticConsumer;
use crate::root_runtime::{AppDomainError, StorybookEvidenceError};
use crate::window::exit::{
    NativeHostCreationError, WindowExitError, WindowLifecycleFailure, finish_native, record_first,
};
use std::{
    fs::File,
    sync::{Arc, Mutex},
};

#[path = "window_exit/poison_boundary.rs"]
mod poison_boundary;

#[test]
fn first_host_failure_and_native_constructor_error_are_retained_unit() -> TestResult {
    let directory = tempfile::tempdir()?;
    let first = first_failure(directory.path())?;
    let exit = native_exit(&first)?;
    crate::tests::WindowErrorContract::inspect(&exit, &first)?;
    assert!(!exit.poisoned);
    assert!(exit.native.is_some());
    let Some(WindowLifecycleFailure::Host(retained)) = exit.lifecycle else {
        return Err("first host lost".into());
    };
    assert!(Arc::ptr_eq(&first.0, &retained.0));
    Ok(())
}

fn first_failure(
    path: &std::path::Path,
) -> super::TestResult<crate::root_runtime::StorybookRootError> {
    let mut consumer =
        WorkspaceDiagnosticConsumer::new(Box::new(File::create(path.join("sink.log"))?));
    consumer
        .complete::<()>(
            Vec::new(),
            Err(AppDomainError::Evidence(
                StorybookEvidenceError::NotConsumed,
            )),
        )
        .require_failure("original")
}

fn native_exit(
    first: &crate::root_runtime::StorybookRootError,
) -> super::TestResult<WindowExitError> {
    let slot = Arc::new(Mutex::new(None));
    record_first(&slot, WindowLifecycleFailure::Host(first.clone()));
    record_first(
        &slot,
        WindowLifecycleFailure::Frame(crate::root_runtime::RawDebugError::new(
            crate::app_update_fence::FrameRegression {
                last: 1,
                attempted: 0,
            },
        )),
    );
    let native: Box<dyn std::error::Error + Send + Sync> =
        Box::new(NativeHostCreationError(first.clone()));
    finish_native(&slot, Err(eframe::Error::AppCreation(native))).require_failure("failed exit")
}

#[test]
fn native_creator_error_and_first_fatal_slot_match_actual_bounds_unit() {
    assert_error::<WindowExitError>();
    assert_error::<NativeHostCreationError>();
    assert_send_sync::<Arc<Mutex<Option<WindowLifecycleFailure>>>>();
}

#[test]
fn window_first_terminal_stops_later_poll_show_and_frame_increment_integration() -> TestResult {
    let mut fixture = super::super::Fixture::new()?;
    let owner = std::rc::Rc::clone(
        &fixture
            .app
            .host
            .workspace
            .as_ref()
            .ok_or("workspace")?
            .owner,
    );
    let borrowed = owner.try_borrow_mut()?;
    let context = egui::Context::default();
    render_failed_window(&mut fixture.app, &context);
    drop(borrowed);
    let first = fixture
        .app
        .host
        .begin_workspace_update(&context)
        .require_failure("host latched")?;
    render_failed_window(&mut fixture.app, &context);
    assert_terminal_window_state(&fixture, &first)
}

fn assert_terminal_window_state(
    fixture: &super::super::Fixture,
    first: &crate::root_runtime::StorybookRootError,
) -> TestResult {
    assert_eq!(fixture.app.frames_rendered, 0);
    assert_eq!(
        fixture
            .app
            .host
            .workspace
            .as_ref()
            .ok_or("workspace")?
            .reports
            .claimed_count,
        0
    );
    let slot = fixture
        .app
        .lifecycle_error
        .lock()
        .map_err(|_| "slot poisoned")?;
    let Some(WindowLifecycleFailure::Host(retained)) = slot.as_ref() else {
        return Err("first fatal missing".into());
    };
    assert!(Arc::ptr_eq(&first.0, &retained.0));
    Ok(())
}

fn render_failed_window(app: &mut crate::window::StorybookWindowApp, context: &egui::Context) {
    let output = context.run_ui(super::input(), |ui| {
        app.advance_native(ui.ctx());
        app.render_interactive(ui);
    });
    assert!(output.viewport_output.values().any(|viewport| {
        viewport
            .commands
            .iter()
            .any(|command| matches!(command, egui::ViewportCommand::Close))
    }));
    output.drop_without_applying_deltas();
}

fn assert_error<T: std::error::Error + 'static>() {}
fn assert_send_sync<T: Send + Sync + 'static>() {}
