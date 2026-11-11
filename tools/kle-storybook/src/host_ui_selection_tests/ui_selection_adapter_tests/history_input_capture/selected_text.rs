use super::*;

pub(super) fn run() -> TestResult {
    let original = "旧本文⭐️";
    let replacement = "新しい本文⭐️";
    let host = FunctionalEditorHost::with_document(original, false)?;
    let mut editor = LeaseProvider::new(host.clone())
        .editor()
        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
    let context = context();
    let mut captures = Vec::new();
    support::capture_full_selection(&context, &mut editor, &host)?;
    let mut input = egui::RawInput::default();
    input.events.push(egui::Event::Text(replacement.to_owned()));
    render_captured(&context, &mut editor, &host, input, &mut captures)
        .map_err(std::io::Error::other)?;
    let changed = captures
        .iter()
        .find(|pass| pass.input_text == replacement && pass.after_observation.snapshot().is_some())
        .ok_or("input text capture missing")?;
    assert_eq!(changed.input_selection, host.state().selection);
    assert_eq!(changed.host_text, replacement);
    assert_eq!(host.state().text, replacement);
    Ok(())
}
