use super::*;

pub(super) fn run() -> TestResult {
    let host = FunctionalEditorHost::with_document("heading", false)?;
    let mut editor = LeaseProvider::new(host.clone())
        .editor()
        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
    let context = context();
    capture(&context, &mut editor)?;
    let mut captures = Vec::new();
    let frame = interaction::click_action_with_renderer(
        "heading1",
        katana_ui_core::egui::text_command_surface::KucInteractionActionClass::FloatingToolbar,
        |input| render_captured(&context, &mut editor, &host, input, &mut captures),
    )
    .map_err(std::io::Error::other)?;
    let changed_pass = captures
        .iter()
        .find(|pass| pass.before_text != pass.host_text)
        .ok_or("no captured pass observed the heading effect")?;
    assert_eq!(changed_pass.input_text, "heading");
    assert_eq!(changed_pass.before_text, "heading");
    assert_eq!(changed_pass.host_text, "# heading");
    assert_eq!(host.state().text, "# heading");
    assert_eq!(
        frame.ui_selection_after_input().availability(),
        katana_ui_core::egui::text_command_surface::KucUiSelectionAvailability::FocusedEditable
    );
    Ok(())
}
