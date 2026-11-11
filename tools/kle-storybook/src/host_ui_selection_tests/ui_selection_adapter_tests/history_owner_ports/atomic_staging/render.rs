#![cfg(test)]

use super::*;
use crate::root_runtime::StorybookGenericRootForwarder;
use kle_storybook_host::{HistoryBinding, ObservedStagedDocumentFrame};

pub(super) type Captured = ObservedStagedDocumentFrame;

pub(super) fn input(fixture: &mut Fixture, time: f64, text: &str) -> TestResult<Captured> {
    let binding = fixture.binding;
    input_with_observation(fixture, time, text, time, binding)
}

pub(super) fn input_with_observation(
    fixture: &mut Fixture,
    time: f64,
    text: &str,
    observation_time: f64,
    binding: HistoryBinding,
) -> TestResult<Captured> {
    let source = fixture.host.state();
    let captured = run(fixture, raw_input(time, text), observation_time, binding)?;
    assert_eq!(fixture.host.state(), source);
    fixture.original_disk()?;
    assert!(captured.receipt().consumed_once());
    assert!(
        captured
            .kuc_opaque_frame()
            .ui_selection_after_input()
            .snapshot()
            .is_some()
    );
    Ok(captured)
}

pub(super) fn run(
    fixture: &mut Fixture,
    input: egui::RawInput,
    time: f64,
    binding: HistoryBinding,
) -> TestResult<Captured> {
    let mut pending = Some(fixture.provider.begin_staged_document_frame()?);
    let mut results = Vec::new();
    let context = fixture.context.clone();
    let output = context.run_ui(input, |ui| {
        results.push(show(pending.take(), &mut fixture.editor, ui, time, binding));
    });
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    assert_eq!(results.len(), 1, "ordinary staging requires one real pass");
    crate::test_support_frame_results::finish(results, completed)
        .map_err(|error| fixture::error(error).into())
}

fn show(
    pending: Option<kle_storybook_host::StagedDocumentFrame>,
    editor: &mut EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>,
    ui: &mut egui::Ui,
    time: f64,
    binding: HistoryBinding,
) -> Result<Captured, String> {
    let mut forwarder = StorybookGenericRootForwarder::default();
    let draw = editor.prepare_observed_frame(ui, &mut forwarder);
    pending
        .ok_or("unexpected extra observed pass")?
        .show_observed(time, binding, draw)
        .map_err(|error| format!("observed staging: {error:?}"))
}

pub(super) fn raw_input(time: f64, text: &str) -> egui::RawInput {
    let mut input = egui::RawInput {
        time: Some(time),
        events: vec![egui::Event::Text(text.into())],
        ..Default::default()
    };
    support::set_viewport(&mut input);
    input
}
