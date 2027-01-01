use super::super::history_frame_observation as capture;
use super::*;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, KucInteractionActionClass, KucUiSelectionSnapshot,
};
use kle_storybook_host::{HistoryInputDocument, HistoryTransitionError};

type Editor = EguiTextCommandSurfaceEditor<LeaseProvider>;
type Observation = (HistoryInputDocument, KucUiSelectionSnapshot);

#[test]
fn initial_after_only_migration_refuses_the_real_raw_and_command_body_mismatch() -> TestResult {
    let (host, mut editor, context) = capture::fixture()?;
    let mut observation = None;
    super::super::interaction::click_action_with_renderer(
        "heading1",
        KucInteractionActionClass::FloatingToolbar,
        |input| command(&host, &mut editor, &context, input, &mut observation),
    )
    .map_err(std::io::Error::other)?;
    let (raw, ui) = observation.ok_or("actual divergent raw UI missing")?;
    let before = host.state();
    assert_eq!(raw.text(), "seed");
    assert_eq!(before.text, "# seed");
    let binding = host.history_binding("f174d7b1-2f4b-4fa1-8858-662bd9f7eb91".parse()?);
    assert!(matches!(
        host.observe_history_after(RAPID, binding, ui, &raw),
        Err(HostError::History(
            HistoryTransitionError::MissingObservation
        ))
    ));
    assert_eq!(host.state(), before);
    assert_eq!((before.undo_len, before.redo_len), (1, 0));
    Ok(())
}

fn command(
    host: &FunctionalEditorHost,
    editor: &mut Editor,
    context: &egui::Context,
    input: egui::RawInput,
    observation: &mut Option<Observation>,
) -> Result<EguiTextCommandSurfaceHostRootFrame, String> {
    let mut passes =
        capture::observe(context, editor, host, input, false).map_err(|error| error.to_string())?;
    for pass in &passes {
        if pass.input_document.text() != pass.after_document.text() {
            let ui = pass
                .after
                .snapshot()
                .cloned()
                .ok_or("raw after UI missing")?;
            *observation = Some((pass.input_document.clone(), ui));
        }
    }
    Ok(passes.pop().ok_or("command pass missing")?.frame)
}
