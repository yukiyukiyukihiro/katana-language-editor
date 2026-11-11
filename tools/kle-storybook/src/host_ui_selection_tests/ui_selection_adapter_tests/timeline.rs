#[path = "timeline/document.rs"]
mod document;
#[path = "timeline/key_cycle.rs"]
mod key_cycle;
use super::*;
use katana_language_editor::editing::EditingTimeline;
use katana_ui_core::egui::text_command_surface::{
    KucUiSelectionAvailability, KucUiSelectionSnapshot,
};

#[test]
fn key_selection_timeline_undo_redo_restores_public_snapshot() -> TestResult {
    key_cycle::run()
}

#[test]
fn frame_metadata_change_does_not_add_equal_selection_state() -> TestResult {
    let host = FunctionalEditorHost::with_document("selection", false)?;
    let mut editor = LeaseProvider::new(host)
        .editor()
        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
    let context = context();
    let saved = capture(&context, &mut editor)?;
    let frame = render_frame(&context, &mut editor, egui::RawInput::default())
        .map_err(std::io::Error::other)?;
    let observation = frame.ui_selection_after_input();
    assert_eq!(
        observation.availability(),
        KucUiSelectionAvailability::FocusedEditable
    );
    let same_selection = observation
        .snapshot()
        .cloned()
        .ok_or_else(|| std::io::Error::other("focused snapshot missing"))?;
    assert_eq!(saved, same_selection);
    let mut timeline = EditingTimeline::new();
    timeline.feed_state(0.0, &saved)?;
    timeline.feed_state(0.1, &same_selection)?;
    assert_eq!(timeline.undo_len(&same_selection), 0);
    Ok(())
}

fn press<Provider>(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<Provider>,
    key: egui::Key,
) -> TestResult<KucUiSelectionSnapshot>
where
    Provider: katana_language_editor::HostProjectionProvider<
        Lease = katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease,
    >,
    Provider::Error: std::fmt::Debug,
{
    let mut input = egui::RawInput::default();
    input.events.push(egui::Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    let frame = render_frame(context, editor, input).map_err(std::io::Error::other)?;
    frame
        .ui_selection_after_input()
        .snapshot()
        .cloned()
        .ok_or_else(|| std::io::Error::other("key frame had no focused snapshot").into())
}

fn restore<Provider>(
    editor: &mut EguiTextCommandSurfaceEditor<Provider>,
    snapshot: &KucUiSelectionSnapshot,
) -> TestResult
where
    Provider: katana_language_editor::HostProjectionProvider<
        Lease = katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease,
    >,
    Provider::Error: std::fmt::Debug,
{
    editor
        .restore_ui_selection_once(&snapshot.restore_request())
        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
    Ok(())
}

fn observe<Provider>(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<Provider>,
) -> TestResult<KucUiSelectionSnapshot>
where
    Provider: katana_language_editor::HostProjectionProvider<
        Lease = katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease,
    >,
    Provider::Error: std::fmt::Debug,
{
    let frame =
        render_frame(context, editor, egui::RawInput::default()).map_err(std::io::Error::other)?;
    if frame.ui_selection_after_input().availability()
        != KucUiSelectionAvailability::FocusedEditable
    {
        return Err(std::io::Error::other("restore frame lost editable focus").into());
    }
    frame
        .ui_selection_after_input()
        .snapshot()
        .cloned()
        .ok_or_else(|| std::io::Error::other("restore frame snapshot missing").into())
}
