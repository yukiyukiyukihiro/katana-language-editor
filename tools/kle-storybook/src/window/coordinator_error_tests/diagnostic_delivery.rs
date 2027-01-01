#![cfg(test)]

use super::{TestResult, app};
use crate::diagnostic_pointer::primary_click;
use crate::functional_run::{FunctionalRunError, FunctionalRunState};
use crate::host_types_runtime::host_workspace::diagnostics::WorkspaceDiagnosticConsumer;
use kle_storybook_host::GroupLifecycleAction;
use std::sync::Arc;

#[path = "diagnostic_delivery/setup.rs"]
mod setup;
#[path = "diagnostic_delivery/verification.rs"]
mod verification;
#[path = "diagnostic_delivery/writer.rs"]
mod writer;

#[test]
fn native_callback_render_failure_keeps_delivery_secondary() -> TestResult {
    let directory = tempfile::tempdir()?;
    let source = directory.path().join("first.md");
    std::fs::write(&source, "first")?;
    let mut app = app(directory.path())?;
    let group = setup::first_group(&mut app, &source)?;

    let context = egui::Context::default();
    context.enable_accesskit();
    let target = setup::prime(&mut app, &context)?;
    let log = directory.path().join("readonly-diagnostics.log");
    let queued = GroupLifecycleAction::ToggleCollapse { id: group };
    let counts = install_readonly_sink(&mut app, &log)?;
    let action_frame = trigger_callback(&mut app, &context, target)?;
    assert_queued_action(&app, &queued)?;
    let _drained = context.run_logic(&FunctionalRunState::input(), |ctx| app.advance_native(ctx));
    let error = verification::host_failure(&app)?;
    verification::failure(&error, &counts, action_frame)?;
    assert_eq!(std::fs::read_to_string(&source)?, "first");
    assert_retry_is_sticky(&mut app, &context, &error, &counts, &log, &queued)?;
    Ok(())
}

fn install_readonly_sink(
    app: &mut crate::window::StorybookWindowApp,
    log: &std::path::Path,
) -> Result<std::rc::Rc<writer::Counts>, Box<dyn std::error::Error>> {
    std::fs::write(log, b"unchanged")?;
    let (sink, counts) = writer::CountedFile::new(std::fs::File::open(log)?);
    app.host.diagnostics = WorkspaceDiagnosticConsumer::new(Box::new(sink));
    Ok(counts)
}

fn trigger_callback(
    app: &mut crate::window::StorybookWindowApp,
    context: &egui::Context,
    target: egui::Pos2,
) -> Result<u64, Box<dyn std::error::Error>> {
    let action_frame = context.cumulative_frame_nr();
    let mut action = FunctionalRunState::input();
    action.events = primary_click(target);
    let failed_frame = context.run_ui(action, |ui| {
        app.advance_native(ui.ctx());
        if ui.ctx().current_pass_index() == 0 {
            app.render_interactive(ui);
            ui.ctx()
                .request_discard("exercise render failure after real callback");
        } else {
            let empty = egui::Rect::from_min_size(ui.min_rect().min, egui::Vec2::ZERO);
            ui.scope_builder(egui::UiBuilder::new().max_rect(empty), |ui| {
                app.render_interactive(ui);
            });
        }
    });
    failed_frame.drop_without_applying_deltas();
    Ok(action_frame)
}

fn assert_queued_action(
    app: &crate::window::StorybookWindowApp,
    queued: &GroupLifecycleAction,
) -> TestResult {
    assert_eq!(
        app.host
            .workspace
            .as_ref()
            .ok_or("workspace")?
            .owner
            .try_borrow()?
            .pending_group_popup_action(),
        Some(queued)
    );
    Ok(())
}

fn assert_retry_is_sticky(
    app: &mut crate::window::StorybookWindowApp,
    context: &egui::Context,
    error: &crate::root_runtime::StorybookRootError,
    counts: &writer::Counts,
    log: &std::path::Path,
    queued: &GroupLifecycleAction,
) -> TestResult {
    let attempts = (counts.writes.get(), counts.flushes.get());
    assert_queued_action(app, queued)?;
    assert_eq!(std::fs::read(log)?, b"unchanged");
    let retry = app
        .host
        .prepare_input_frame(context)
        .err()
        .ok_or("terminal diagnostics accepted pending group")?;
    assert_retry_identity(error, retry)?;
    assert_eq!((counts.writes.get(), counts.flushes.get()), attempts);
    assert_eq!(std::fs::read(log)?, b"unchanged");
    assert_queued_action(app, queued)
}

fn assert_retry_identity(
    error: &crate::root_runtime::StorybookRootError,
    retry: FunctionalRunError,
) -> TestResult {
    let FunctionalRunError::Host(retry) = retry else {
        return Err("wrong retry error kind".into());
    };
    if !Arc::ptr_eq(&error.0, &retry.0) {
        return Err("terminal failure identity changed".into());
    }
    Ok(())
}
