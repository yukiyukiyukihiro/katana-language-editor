use super::{TestResult, input};
use crate::host_types::StorybookHost;
use crate::host_types_runtime::WorkspaceLifecycle;
use std::{fs::File, sync::Arc};

#[path = "diagnostic_consumer/app_boundaries.rs"]
mod app_boundaries;
mod file_sink;
mod imported_samples;
mod real_boundaries;
mod real_effects;
mod window_exit;

const LONG_FRAME_COUNT: usize = 34;

pub(super) trait FailureResultExt<T, E> {
    fn require_failure(self, message: &'static str) -> TestResult<E>;
}

impl<T, E> FailureResultExt<T, E> for Result<T, E> {
    fn require_failure(self, message: &'static str) -> TestResult<E> {
        match self {
            Err(error) => Ok(error),
            Ok(_) => Err(message.into()),
        }
    }
}

fn successful_frame(host: &mut StorybookHost, context: &egui::Context) -> TestResult {
    let mut results = Vec::new();
    let output = context.run_ui(input(), |ui| {
        results.push(
            host.begin_workspace_update(ui.ctx())
                .and_then(|()| host.show_interactive(ui)),
        );
    });
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    assert!(crate::test_support_frame_results::finish(results, completed)?.consumed_once());
    Ok(())
}

#[test]
fn terminal_host_poll_and_both_show_entries_keep_same_arc_without_work_integration() -> TestResult {
    let directory = tempfile::tempdir()?;
    let workspace = WorkspaceLifecycle::demo(directory.path())?;
    let sink = directory.path().join("terminal-sink.log");
    let writer = File::create(&sink)?;
    let mut host =
        StorybookHost::with_workspace_and_diagnostic_writer(workspace, Box::new(writer))?;
    let before = std::fs::read(&sink)?;
    let owner = std::rc::Rc::clone(&host.workspace.as_ref().ok_or("workspace")?.owner);
    let borrowed = owner.try_borrow_mut()?;
    let context = egui::Context::default();
    let first = host
        .begin_workspace_update(&context)
        .require_failure("owner borrow")?;
    drop(borrowed);
    let next = host
        .begin_workspace_update(&context)
        .require_failure("latched poll")?;
    assert!(Arc::ptr_eq(&first.0, &next.0));
    assert_terminal_no_work(&host, &sink, &before)?;
    assert_terminal_shows(&mut host, &context, &first, directory.path())
}

fn assert_terminal_no_work(
    host: &StorybookHost,
    sink: &std::path::Path,
    before: &[u8],
) -> TestResult {
    assert_eq!(
        host.workspace
            .as_ref()
            .ok_or("workspace")?
            .reports
            .claimed_count,
        0
    );
    assert_eq!(std::fs::read(sink)?, before);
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

fn assert_terminal_shows(
    host: &mut StorybookHost,
    context: &egui::Context,
    first: &crate::root_runtime::StorybookRootError,
    path: &std::path::Path,
) -> TestResult {
    let mut errors = Vec::new();
    let output = context.run_ui(input(), |ui| {
        errors.push(
            host.show_interactive(ui)
                .require_failure("latched interactive"),
        );
        let result = host.show(ui, path, "terminal", &mut |_| {});
        errors.push(result.require_failure("latched artifact"));
    });
    output.drop_without_applying_deltas();
    for error in errors {
        assert!(Arc::ptr_eq(&first.0, &error?.0));
    }
    assert!(!path.join("terminal.png").exists());
    Ok(())
}
