use super::*;
use crate::{
    host_types::StorybookHost,
    host_types_runtime::CapturedPasses,
    root_runtime::{FinishedRoot, RootPass},
};
#[path = "standalone/direct.rs"]
mod direct;
#[path = "standalone/regressions.rs"]
mod regressions;
#[path = "standalone/rollback_causes.rs"]
mod rollback_causes;
#[path = "standalone/stage_identity.rs"]
mod stage_identity;

pub(super) struct Observation {
    pub(super) before: KucUiSelectionObservation,
    pub(super) after: KucUiSelectionObservation,
    pub(super) availability: KucUiSelectionAvailability,
}

pub(super) fn fixture() -> TestResult<(FunctionalEditorHost, StorybookHost, egui::Context)> {
    let (host, editor, context) = super::fixture()?;
    let storybook = StorybookHost::standalone_from_retained(host.clone(), *editor);
    Ok((host, storybook, context))
}

pub(super) fn observe(
    context: &egui::Context,
    storybook: &mut StorybookHost,
    host: &FunctionalEditorHost,
    raw: egui::RawInput,
    discard: bool,
) -> TestResult<(Pass, Vec<Observation>)> {
    let before = snapshot(host).map_err(std::io::Error::other)?;
    let (capture, observations, completed) = draw(context, storybook, raw, discard)?;
    assert_eq!(snapshot(host).map_err(std::io::Error::other)?, before);
    let (root, _) = storybook.finish_captured(capture, completed, None)?;
    let availability = observations.last().ok_or("no final pass")?.availability;
    let pass = completed_pass(host, before, root, availability)?;
    Ok((pass, observations))
}

fn draw(
    context: &egui::Context,
    storybook: &mut StorybookHost,
    mut raw: egui::RawInput,
    discard: bool,
) -> TestResult<(CapturedPasses, Vec<Observation>, usize)> {
    storybook.prepare_capture(context.cumulative_frame_nr())?;
    support::set_viewport(&mut raw);
    let mut capture = CapturedPasses::default();
    let mut observations = Vec::new();
    let output = context.run_ui(raw, |ui| {
        if discard && capture.results.is_empty() {
            ui.ctx().request_discard("history observation regression");
        }
        capture.run(storybook, ui, false);
        if let Some(Ok(RootPass::Standalone(pass))) = capture.results.last() {
            observations.push(Observation {
                before: pass.before_input_observation().clone(),
                after: pass.after_input_observation().clone(),
                availability: pass.after_input_observation().availability(),
            });
        }
    });
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    Ok((capture, observations, completed))
}

fn completed_pass(
    host: &FunctionalEditorHost,
    source: DocumentSnapshot,
    root: FinishedRoot,
    availability: KucUiSelectionAvailability,
) -> TestResult<Pass> {
    verify_dispatch(host, root.receipt.consumed_once()).map_err(std::io::Error::other)?;
    let after = root.closed.ui_selection_after_input().clone();
    let mut pass = finish_pass(
        host,
        Some((root.before, source)),
        root.input,
        after,
        root.closed,
    )
    .map_err(std::io::Error::other)?;
    pass.after_during_pass = availability;
    Ok(pass)
}
