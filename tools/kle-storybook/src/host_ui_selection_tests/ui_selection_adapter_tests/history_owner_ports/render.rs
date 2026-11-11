use super::*;
use crate::root_runtime::StorybookGenericRootForwarder;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, KucUiSelectionObservation,
};
use kle_storybook_host::HistoryInputDocument;

struct Captured {
    frame: EguiTextCommandSurfaceHostRootFrame,
    raw: HistoryInputDocument,
}

pub(super) fn input(fixture: &mut Fixture, time: f64, events: Vec<egui::Event>) -> TestResult {
    let mut input = egui::RawInput {
        time: Some(time),
        events,
        ..Default::default()
    };
    support::set_viewport(&mut input);
    let context = fixture.context.clone();
    let mut results = Vec::new();
    let output = context.run_ui(input, |ui| results.push(capture_pass(fixture, ui, time)));
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    assert_eq!(
        results.len(),
        1,
        "owner-port scenario requires a genuine single pass"
    );
    let captured =
        crate::test_support_frame_results::finish(results, completed).map_err(fixture::error)?;
    finish(fixture, time, captured)
}

fn finish(fixture: &Fixture, time: f64, captured: Captured) -> TestResult {
    let after = captured
        .frame
        .ui_selection_after_input()
        .snapshot()
        .cloned()
        .ok_or("actual after UI missing")?;
    fixture
        .host
        .observe_history_after(time, fixture.binding, after, &captured.raw)?;
    Ok(())
}

fn capture_pass(fixture: &mut Fixture, ui: &mut egui::Ui, time: f64) -> Result<Captured, String> {
    let host = fixture.host.clone();
    let binding = fixture.binding;
    let mut began = false;
    let result = fixture.editor.show_with_before_input_observer(
        ui,
        &mut StorybookGenericRootForwarder::default(),
        |observation| {
            host.begin_history_input_document()?;
            began = true;
            before(&host, binding, time, observation)
        },
    );
    let raw = if began {
        host.take_history_input_document()
            .map_err(|error| format!("take: {error:?}"))?
    } else {
        None
    };
    let (frame, receipt) = result.map_err(|error| format!("owner frame: {error:?}"))?;
    assert!(receipt.consumed_once());
    Ok(Captured {
        frame,
        raw: raw.ok_or("raw input document missing")?,
    })
}

fn before(
    host: &FunctionalEditorHost,
    binding: kle_storybook_host::HistoryBinding,
    time: f64,
    observation: KucUiSelectionObservation,
) -> Result<(), HostError> {
    let ui = observation.snapshot().cloned().ok_or(HostError::History(
        kle_storybook_host::HistoryTransitionError::MissingObservation,
    ))?;
    host.observe_history_before(time, binding, ui)
}
