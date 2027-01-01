use super::*;
use crate::functional_run::FunctionalRunState;

pub(in super::super) fn capture_full_selection(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<LeaseProvider>,
    host: &FunctionalEditorHost,
) -> TestResult<KucUiSelectionSnapshot> {
    capture(context, editor)?;
    let input = egui::RawInput {
        events: FunctionalRunState::select_all(),
        ..Default::default()
    };
    let frame = render_frame(context, editor, input).map_err(std::io::Error::other)?;
    verify_full_selection(host)?;
    host.take_history_input_document()?;
    let observation = frame.ui_selection_after_input();
    if observation.availability() != KucUiSelectionAvailability::FocusedEditable {
        return Err(format!(
            "select-all lost editable focus: {:?}",
            observation.availability()
        )
        .into());
    }
    observation
        .snapshot()
        .cloned()
        .ok_or_else(|| "select-all snapshot missing".into())
}

fn verify_full_selection(host: &FunctionalEditorHost) -> TestResult {
    let state = host.state();
    if state.selection.range() != (0..state.text.len()) {
        return Err(format!(
            "select-all did not select the entire document: {:?}",
            state.selection
        )
        .into());
    }
    Ok(())
}
