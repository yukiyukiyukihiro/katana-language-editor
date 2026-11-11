use super::{StorybookWindowApp, WindowLifecycleFailure};
use crate::host_types::StorybookHost;
use std::sync::{Arc, Mutex};

type TestResult = Result<(), Box<dyn std::error::Error>>;

pub(super) fn app(
    path: &std::path::Path,
) -> Result<StorybookWindowApp, Box<dyn std::error::Error>> {
    Ok(StorybookWindowApp {
        host: StorybookHost::functional_workspace(path)?,
        frame_limit: None,
        frames_rendered: 0,
        lifecycle_error: Arc::new(Mutex::new(None)),
        coordinator: Default::default(),
    })
}

fn input() -> egui::RawInput {
    crate::functional_run::FunctionalRunState::input()
}

#[test]
fn discarded_passes_flush_once_before_next_preparation() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut app = app(directory.path())?;
    let context = egui::Context::default();
    run_discarded_frame(&mut app, &context)?;
    assert_eq!(app.frames_rendered, 1);
    assert_idle_logic(&mut app, &context)?;
    run_real_frame(&mut app, &context);
    assert_eq!(app.frames_rendered, 2);
    app.coordinator.flush_on_exit(&mut app.host)?;
    app.coordinator.flush_on_exit(&mut app.host)?;
    Ok(())
}

fn run_discarded_frame(app: &mut StorybookWindowApp, context: &egui::Context) -> TestResult {
    let mut passes = 0;
    let output = context.run_ui(input(), |ui| {
        app.advance_native(ui.ctx());
        app.render_interactive(ui);
        passes += 1;
        if passes == 1 {
            ui.ctx().request_discard("native coordinator test");
        }
    });
    output.drop_without_applying_deltas();
    assert!(passes >= 2);
    Ok(())
}

fn assert_idle_logic(app: &mut StorybookWindowApp, context: &egui::Context) -> TestResult {
    let _hidden = context.run_logic(&input(), |ctx| app.advance_native(ctx));
    assert_eq!(app.frames_rendered, 1);
    assert!(app.lifecycle_error.lock().map_err(|_| "slot")?.is_none());
    let _hidden_again = context.run_logic(&input(), |ctx| app.advance_native(ctx));
    assert_eq!(app.frames_rendered, 1);
    Ok(())
}

fn run_real_frame(app: &mut StorybookWindowApp, context: &egui::Context) {
    let output = context.run_ui(input(), |ui| {
        app.advance_native(ui.ctx());
        app.render_interactive(ui);
    });
    output.drop_without_applying_deltas();
}

#[test]
fn exit_before_real_completion_is_rejected() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut app = app(directory.path())?;
    let context = egui::Context::default();
    let mut failure = None;
    let output = context.run_ui(input(), |ui| {
        app.advance_native(ui.ctx());
        app.render_interactive(ui);
        failure = app.coordinator.flush_on_exit(&mut app.host).err();
    });
    output.drop_without_applying_deltas();
    assert!(matches!(
        failure,
        Some(WindowLifecycleFailure::Coordinator(_))
    ));
    Ok(())
}

#[test]
fn duplicate_pass_and_foreign_context_are_rejected() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut app = app(directory.path())?;
    let context = egui::Context::default();
    let mut duplicate = None;
    let output = context.run_ui(input(), |ui| {
        app.advance_native(ui.ctx());
        app.render_interactive(ui);
        duplicate = app.coordinator.show(&mut app.host, ui).err();
    });
    output.drop_without_applying_deltas();
    assert!(matches!(
        duplicate,
        Some(WindowLifecycleFailure::Coordinator(_))
    ));
    let foreign = egui::Context::default();
    let _hidden = foreign.run_logic(&input(), |ctx| {
        assert!(matches!(
            app.coordinator.advance(&mut app.host, ctx),
            Err(WindowLifecycleFailure::Coordinator(_))
        ));
    });
    Ok(())
}

#[test]
fn skipped_real_frame_is_rejected() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut app = app(directory.path())?;
    let context = egui::Context::default();
    let output = context.run_ui(input(), |ui| {
        app.advance_native(ui.ctx());
        app.render_interactive(ui);
    });
    output.drop_without_applying_deltas();
    let output = context.run_ui(input(), |_| {});
    output.drop_without_applying_deltas();
    let _hidden = context.run_logic(&input(), |ctx| {
        assert!(matches!(
            app.coordinator.advance(&mut app.host, ctx),
            Err(WindowLifecycleFailure::Coordinator(_))
        ));
    });
    Ok(())
}

#[test]
fn non_root_viewport_is_rejected() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut app = app(directory.path())?;
    let context = egui::Context::default();
    let mut raw = input();
    raw.viewport_id = egui::ViewportId::from_hash_of("foreign");
    raw.viewports
        .insert(raw.viewport_id, egui::ViewportInfo::default());
    let mut failure = None;
    let output = context.run_ui(raw, |ui| {
        failure = app.coordinator.show(&mut app.host, ui).err();
    });
    output.drop_without_applying_deltas();
    assert!(matches!(
        failure,
        Some(WindowLifecycleFailure::Coordinator(_))
    ));
    Ok(())
}
