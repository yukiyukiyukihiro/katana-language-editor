use super::*;
use crate::root_runtime::StorybookGenericRootForwarder;
use katana_language_editor::editing::ByteSelection;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, KucUiSelectionObservation,
};

#[path = "history_input_capture/selected_text.rs"]
mod selected_text;
#[path = "history_input_capture/toolbar_effect.rs"]
mod toolbar_effect;

#[derive(Debug)]
struct PassCapture {
    input_text: String,
    input_selection: ByteSelection,
    host_text: String,
    before_text: String,
    after_observation: KucUiSelectionObservation,
}

fn render_captured(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<LeaseProvider>,
    host: &FunctionalEditorHost,
    mut input: egui::RawInput,
    captures: &mut Vec<PassCapture>,
) -> Result<EguiTextCommandSurfaceHostRootFrame, String> {
    support::set_viewport(&mut input);
    let mut frame = None;
    let mut failure = None;
    let output = context.run_ui(input, |ui| {
        if failure.is_some() {
            return;
        }
        match capture_pass(editor, host, ui) {
            Ok((closed, capture)) => {
                captures.push(capture);
                frame = Some(closed);
            }
            Err(error) => {
                failure.get_or_insert(error);
            }
        }
    });
    output.drop_without_applying_deltas();
    if let Some(error) = failure {
        return Err(error);
    }
    frame.ok_or_else(|| "frame not rendered".to_owned())
}

fn capture_pass(
    editor: &mut EguiTextCommandSurfaceEditor<LeaseProvider>,
    host: &FunctionalEditorHost,
    ui: &mut egui::Ui,
) -> Result<(EguiTextCommandSurfaceHostRootFrame, PassCapture), String> {
    let mut began = false;
    let mut before = None;
    let mut forwarder = StorybookGenericRootForwarder::default();
    let result = editor.show_with_before_input_observer(ui, &mut forwarder, |_| {
        host.begin_history_input_document()
            .map_err(|error| format!("begin capture: {error:?}"))?;
        began = true;
        before = Some(host.state().text);
        Ok::<(), String>(())
    });
    let taken = if began {
        host.take_history_input_document()
            .map_err(|error| format!("take capture: {error:?}"))
    } else {
        Ok(None)
    };
    let (frame, receipt) = result.map_err(|error| match &taken {
        Err(cleanup) => format!("observed frame: {error:?}; capture cleanup: {cleanup}"),
        Ok(_) => format!("observed frame: {error:?}"),
    })?;
    let document = taken?.ok_or("input document missing")?;
    let capture = finish_capture(host, document, before, &frame, receipt.consumed_once())?;
    Ok((frame, capture))
}

fn finish_capture(
    host: &FunctionalEditorHost,
    document: kle_storybook_host::HistoryInputDocument,
    before: Option<String>,
    frame: &EguiTextCommandSurfaceHostRootFrame,
    consumed_once: bool,
) -> Result<PassCapture, String> {
    if let Some(error) = host.last_effect_error() {
        return Err(format!("host effect failed: {error}"));
    }
    if !consumed_once {
        return Err("root dispatch receipt was not consumed".to_owned());
    }
    let capture = PassCapture {
        input_text: document.text().to_owned(),
        input_selection: document.selection(),
        host_text: host.state().text,
        before_text: before.ok_or("before document missing")?,
        after_observation: frame.ui_selection_after_input().clone(),
    };
    Ok(capture)
}

#[test]
fn selected_text_input_is_captured_from_real_root() -> TestResult {
    selected_text::run()
}

#[test]
fn toolbar_effect_does_not_replace_per_pass_input_body() -> TestResult {
    toolbar_effect::run()
}
