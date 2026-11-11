use super::{WindowLifecycleFailure, coordinator_tests::app};
use std::error::Error;

#[path = "coordinator_error_tests/diagnostic_delivery.rs"]
mod diagnostic_delivery;
#[path = "coordinator_error_tests/pass_failure.rs"]
mod pass_failure;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn input() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::Vec2::ZERO,
        )),
        ..crate::functional_run::FunctionalRunState::input()
    }
}

#[test]
fn real_failed_passes_retain_original_causes() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut app = app(directory.path())?;
    open_second_document(&mut app, directory.path())?;
    let context = egui::Context::default();
    let passes = run_discarded_error_frame(&mut app, &context)?;
    let error = terminal_host_error(&mut app)?;
    pass_failure::assert_pass_failure(&error, passes)?;
    pass_failure::assert_sticky(&mut app.host, &context, directory.path(), &error)
}

fn open_second_document(
    app: &mut crate::window::StorybookWindowApp,
    directory: &std::path::Path,
) -> TestResult {
    let second = directory.join("second.md");
    std::fs::write(&second, "second")?;
    let workspace = app.host.workspace.as_ref().ok_or("workspace")?;
    let operation = workspace.owner.try_borrow_mut()?.create_group_and_open(
        String::new(),
        "#445566".into(),
        vec![second],
    )?;
    operation.binding_epoch?;
    operation.outcome.dispatch.save_before_open?;
    Ok(())
}

fn run_discarded_error_frame(
    app: &mut crate::window::StorybookWindowApp,
    context: &egui::Context,
) -> Result<usize, Box<dyn std::error::Error>> {
    let mut passes = 0;
    let output = context.run_ui(input(), |ui| {
        app.advance_native(ui.ctx());
        app.render_interactive(ui);
        passes += 1;
        if passes == 1 {
            ui.ctx().request_discard("retain both failures");
        }
    });
    let viewport = output
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .ok_or("root viewport")?;
    assert_eq!(viewport.repaint_delay, std::time::Duration::ZERO);
    output.drop_without_applying_deltas();
    assert!(passes >= 2);
    Ok(passes)
}

fn terminal_host_error(
    app: &mut crate::window::StorybookWindowApp,
) -> Result<crate::root_runtime::StorybookRootError, Box<dyn std::error::Error>> {
    let error = app
        .coordinator
        .flush_on_exit(&mut app.host)
        .err()
        .ok_or("missing error")?;
    let WindowLifecycleFailure::Host(error) = error else {
        return Err("wrong error".into());
    };
    Ok(error)
}

#[test]
fn rejected_pass_retains_real_count_and_original_error() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut app = app(directory.path())?;
    open_second_document(&mut app, directory.path())?;
    let context = egui::Context::default();
    let failure = rejected_frame(&mut app, &context);
    let WindowLifecycleFailure::Coordinator(error) = failure.ok_or("missing rejection")? else {
        return Err("wrong error".into());
    };
    let details = error.to_string();
    assert!(
        details.contains("recorded=1, completed=Some(0)"),
        "{details}"
    );
    assert!(details.contains("(0,"), "{details}");
    assert!(
        error
            .source()
            .and_then(|source| source.downcast_ref::<crate::root_runtime::AppDomainError>())
            .is_some()
    );
    Ok(())
}

fn rejected_frame(
    app: &mut crate::window::StorybookWindowApp,
    context: &egui::Context,
) -> Option<WindowLifecycleFailure> {
    let mut failure = None;
    let output = context.run_ui(input(), |ui| {
        app.advance_native(ui.ctx());
        app.render_interactive(ui);
        failure = app.coordinator.show(&mut app.host, ui).err();
    });
    output.drop_without_applying_deltas();
    failure
}
