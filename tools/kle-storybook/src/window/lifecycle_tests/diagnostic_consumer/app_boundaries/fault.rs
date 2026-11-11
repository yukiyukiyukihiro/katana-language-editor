use super::{AppCase, FailureResultExt, TestResult, input};
use crate::root_runtime::StorybookRootError;
use std::{io::Seek, rc::Rc, sync::Arc};

pub(super) fn assert_no_further_work(case: &mut AppCase, first: &StorybookRootError) -> TestResult {
    let bytes = std::fs::read(case.sink())?;
    let position = case.sink_probe.stream_position()?;
    let document = std::fs::read(case.document())?;
    let workspace = case.host.workspace.as_ref().ok_or("workspace")?;
    let claimed = workspace.reports.claimed_count;
    let owner = Rc::clone(&workspace.owner);
    let borrowed = owner.try_borrow_mut()?;
    assert_terminal_poll(case, first)?;
    assert_terminal_show_entries(case, first)?;
    drop(borrowed);
    assert_workspace_unchanged(case, claimed)?;
    assert_eq!(case.sink_probe.stream_position()?, position);
    assert_eq!(std::fs::read(case.sink())?, bytes);
    assert_eq!(std::fs::read(case.document())?, document);
    Ok(())
}

fn assert_terminal_poll(case: &mut AppCase, first: &StorybookRootError) -> TestResult {
    let next = case
        .host
        .begin_workspace_update(&case.context)
        .require_failure("terminal poll")?;
    assert!(Arc::ptr_eq(&first.0, &next.0));
    Ok(())
}

fn assert_workspace_unchanged(case: &AppCase, claimed: usize) -> TestResult {
    let workspace = case.host.workspace.as_ref().ok_or("workspace")?;
    assert_eq!(workspace.reports.claimed_count, claimed);
    assert!(workspace.effects.drain().is_empty());
    Ok(())
}

fn assert_terminal_show_entries(case: &mut AppCase, first: &StorybookRootError) -> TestResult {
    let blocked = case.directory.path().join("terminal-artifact");
    let mut callbacks = 0;
    let mut result = None;
    let output = case.context.run_ui(input(), |ui| {
        result = Some(assert_show_errors(
            &mut case.host,
            ui,
            &blocked,
            first,
            &mut callbacks,
        ));
    });
    output.drop_without_applying_deltas();
    result.ok_or("terminal show entries not called")??;
    assert_eq!(callbacks, 0);
    assert!(!blocked.exists());
    Ok(())
}

fn assert_show_errors(
    host: &mut super::StorybookHost,
    ui: &mut egui::Ui,
    path: &std::path::Path,
    first: &StorybookRootError,
    callbacks: &mut usize,
) -> TestResult {
    let interactive = host
        .show_interactive(ui)
        .require_failure("terminal interactive")?;
    assert!(Arc::ptr_eq(&first.0, &interactive.0));
    let artifact = host
        .show(ui, path, "no-write", &mut |_| {
            *callbacks += 1;
        })
        .require_failure("terminal artifact")?;
    assert!(Arc::ptr_eq(&first.0, &artifact.0));
    Ok(())
}
