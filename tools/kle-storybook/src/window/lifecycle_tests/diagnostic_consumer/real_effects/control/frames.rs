use super::{LeaseMode, RawDebugError, RealEffects, TestResult};
use crate::host_types_runtime::WorkspaceLifecycle;
use katana_language_editor_egui::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame,
};

pub(super) fn current_frame(
    source: &mut RealEffects,
    mode: LeaseMode,
    raw: egui::RawInput,
) -> TestResult<EguiTextCommandSurfaceHostRootFrame> {
    let RealEffects {
        workspace,
        root,
        context,
        ..
    } = source;
    let mut results = Vec::new();
    let mut callback_count = 0_usize;
    let output = context.run_ui(raw, |ui| {
        callback_count += 1;
        log_pass_header(mode, callback_count, ui, !results.is_empty());
        let current = show_for_mode(workspace, root, mode, ui);
        log_pass_result(mode, callback_count, &current);
        results.push(current);
    });
    log_frame_summary(mode, callback_count);
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    crate::test_support_frame_results::finish(results, completed)
        .map_err(|error| Box::new(RawDebugError::new(error)) as Box<dyn std::error::Error>)
}

fn show_for_mode(
    workspace: &WorkspaceLifecycle,
    root: &mut EguiTextCommandSurfaceHostRoot,
    mode: LeaseMode,
    ui: &mut egui::Ui,
) -> TestResult<EguiTextCommandSurfaceHostRootFrame> {
    if matches!(mode, LeaseMode::SynchronizeEachFrame) {
        let lease = workspace
            .provider()
            .synchronize_lease()
            .map_err(RawDebugError::new)?;
        root.synchronize_with_lease(lease)
            .map_err(RawDebugError::new)?;
    }
    root.show(ui)
        .map_err(|error| RawDebugError::new(error).into())
}

fn log_pass_header(mode: LeaseMode, callback: usize, ui: &egui::Ui, prior_recorded: bool) {
    eprintln!(
        "selection control mode={mode:?} callback={callback} egui_frame={} pass_index={} cumulative_pass={} prior_result_retained={prior_recorded}",
        ui.ctx().cumulative_frame_nr(),
        ui.ctx().current_pass_index(),
        ui.ctx().cumulative_pass_nr(),
    );
}

fn log_pass_result(
    mode: LeaseMode,
    callback: usize,
    result: &TestResult<EguiTextCommandSurfaceHostRootFrame>,
) {
    eprintln!(
        "selection control mode={mode:?} callback={callback} root_result={:?}",
        result.as_ref().map(|frame| (
            frame.record().presentation_revision(),
            frame.record().state_revision(),
        )),
    );
}

fn log_frame_summary(mode: LeaseMode, callback_count: usize) {
    eprintln!(
        "selection control mode={mode:?} callback_count={callback_count} prior_results_retained={}",
        callback_count.saturating_sub(1),
    );
}

pub(super) fn owner_state(source: &RealEffects) -> TestResult<kle_storybook_host::DocumentState> {
    let owner = source.workspace.owner.try_borrow()?;
    match owner.view().active {
        kle_storybook_host::ActiveDocumentView::Text { state, .. } => Ok(state),
        _ => Err("selection control requires the real active text document".into()),
    }
}
