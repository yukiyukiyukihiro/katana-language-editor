use super::*;
use crate::root_runtime::StorybookGenericRootForwarder;

pub(in super::super) fn observe(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<LeaseProvider>,
    host: &FunctionalEditorHost,
    mut input: egui::RawInput,
    discard: bool,
) -> TestResult<Vec<Pass>> {
    debug_assert!(!discard);
    support::set_viewport(&mut input);
    editor.synchronize_projection().map_err(debug_error)?;
    let document = snapshot(host).map_err(std::io::Error::other)?;
    let (pending, availability) = draw(context, editor, input)?;
    host.begin_history_input_document()?;
    let result =
        editor.forward_observed_unforwarded(pending, &mut StorybookGenericRootForwarder::default());
    let taken = host.take_history_input_document()?;
    let (before, frame, receipt) = result.map_err(debug_error)?.into_parts();
    verify_dispatch(host, receipt.consumed_once()).map_err(std::io::Error::other)?;
    let after = frame.ui_selection_after_input().clone();
    let mut pass = finish_pass(host, Some((before, document)), taken, after, frame)
        .map_err(std::io::Error::other)?;
    pass.after_during_pass = availability;
    Ok(vec![pass])
}

fn draw(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<LeaseProvider>,
    input: egui::RawInput,
) -> TestResult<(
    katana_language_editor_egui::UnforwardedKucFrame,
    KucUiSelectionAvailability,
)> {
    let mut passes = Vec::new();
    let output = context.run_ui(input, |ui| {
        passes.push(editor.show_current_unforwarded(ui).map(|pending| {
            let availability = pending.after_input_observation().availability();
            (pending, availability)
        }));
    });
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    crate::test_support_frame_results::finish(passes, completed)
        .map_err(|error| debug_error(error).into())
}

fn debug_error(error: impl std::fmt::Debug) -> std::io::Error {
    std::io::Error::other(format!("{error:?}"))
}
