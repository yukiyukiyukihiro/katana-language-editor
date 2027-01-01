use super::super::super::*;
use super::super::{observe, restore};
use katana_language_editor::editing::EditingTimeline;
use katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot;

const ORIGINAL: &str = "一行目\n日本語⭐️の本文\n三行目";
const REPLACEMENT: &str = "独立した置換⭐️";
type Payload = (
    String,
    KucUiSelectionSnapshot,
    kle_storybook_host::HistorySelectionPoint,
);
type Editor = EguiTextCommandSurfaceEditor<LeaseProvider>;

#[test]
fn real_text_replacement_timeline_preserves_body_and_opaque_ui_selection() -> TestResult {
    run_real_replacement_cycle()
}

fn run_real_replacement_cycle() -> TestResult {
    let host = FunctionalEditorHost::with_document(ORIGINAL, false)?;
    let mut editor = LeaseProvider::new(host.clone())
        .editor()
        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
    let context = context();
    let original = capture_original(&context, &mut editor, &host)?;
    assert_host_state(&host, ORIGINAL, false, 0, 0);
    let before_edit = host.state();
    let mut timeline = EditingTimeline::new();
    timeline.checkpoint(&original);
    replace_selected_text(&context, &mut editor)?;
    let replacement = (
        REPLACEMENT.to_owned(),
        capture(&context, &mut editor)?,
        host.capture_history_selection()?,
    );
    assert_eq!(host.state().revision, before_edit.revision + 1);
    assert_host_state(&host, REPLACEMENT, true, 1, 0);
    timeline.checkpoint(&replacement);
    assert_timeline_roundtrip(
        &context,
        &mut editor,
        &host,
        &mut timeline,
        &original,
        &replacement,
    )
}

fn assert_timeline_roundtrip(
    context: &egui::Context,
    editor: &mut Editor,
    host: &FunctionalEditorHost,
    timeline: &mut EditingTimeline<Payload>,
    original: &Payload,
    replacement: &Payload,
) -> TestResult {
    let undo = toolbar_undo(context, editor, host, timeline, original, replacement)?;
    toolbar_redo(context, editor, host, timeline, &undo, replacement)
}

fn capture_original(
    context: &egui::Context,
    editor: &mut Editor,
    host: &FunctionalEditorHost,
) -> TestResult<Payload> {
    Ok((
        ORIGINAL.to_owned(),
        support::capture_full_selection(context, editor, host)?,
        host.capture_history_selection()?,
    ))
}

fn replace_selected_text(context: &egui::Context, editor: &mut Editor) -> TestResult {
    let input = egui::RawInput {
        events: vec![egui::Event::Text(REPLACEMENT.into())],
        ..Default::default()
    };
    render_frame(context, editor, input).map_err(std::io::Error::other)?;
    Ok(())
}

fn toolbar_undo(
    context: &egui::Context,
    editor: &mut Editor,
    host: &FunctionalEditorHost,
    timeline: &mut EditingTimeline<Payload>,
    original: &Payload,
    replacement: &Payload,
) -> TestResult<Payload> {
    let before_undo = host.state();
    let undo = timeline
        .undo(replacement)
        .ok_or("timeline had no undo payload")?;
    assert_eq!(undo, *original);
    interaction::click_toolbar_action(context, editor, "undo").map_err(std::io::Error::other)?;
    assert_eq!(host.state().revision, before_undo.revision + 1);
    assert_host_state(host, &undo.0, true, 0, 1);
    restore_after_body_matches(editor, host, &undo)?;
    assert_restored_frames(context, editor, host, &undo)?;
    assert_eq!(host.state().revision, before_undo.revision + 1);
    assert_host_state(host, &undo.0, true, 0, 1);
    Ok(undo)
}

fn toolbar_redo(
    context: &egui::Context,
    editor: &mut Editor,
    host: &FunctionalEditorHost,
    timeline: &mut EditingTimeline<Payload>,
    undo: &Payload,
    replacement: &Payload,
) -> TestResult {
    let before_redo = host.state();
    let redo = timeline.redo(undo).ok_or("timeline had no redo payload")?;
    assert_eq!(redo, *replacement);
    interaction::click_toolbar_action(context, editor, "redo").map_err(std::io::Error::other)?;
    assert_eq!(host.state().revision, before_redo.revision + 1);
    assert_host_state(host, &redo.0, true, 1, 0);
    restore_after_body_matches(editor, host, &redo)?;
    assert_restored_frames(context, editor, host, &redo)?;
    assert_eq!(host.state().revision, before_redo.revision + 1);
    assert_host_state(host, &redo.0, true, 1, 0);
    Ok(())
}

fn restore_after_body_matches(
    editor: &mut Editor,
    host: &FunctionalEditorHost,
    payload: &Payload,
) -> TestResult {
    if host.state().text != payload.0 {
        return Err(std::io::Error::other("host text differs before selection restore").into());
    }
    host.restore_history_selection(&payload.2, host.state().revision)?;
    assert_eq!(host.state().selection, payload.2.selection());
    restore(editor, &payload.1)
}

fn assert_restored_frames(
    context: &egui::Context,
    editor: &mut Editor,
    host: &FunctionalEditorHost,
    payload: &Payload,
) -> TestResult {
    let expected = host.state();
    assert_eq!(expected.selection, payload.2.selection());
    for pass in 0..2 {
        assert_eq!(
            observe(context, editor)?,
            payload.1,
            "restored frame {pass}: {expected:?}"
        );
        assert_eq!(host.state(), expected);
    }
    Ok(())
}

fn assert_host_state(
    host: &FunctionalEditorHost,
    text: &str,
    dirty: bool,
    undo_len: usize,
    redo_len: usize,
) {
    let state = host.state();
    assert_eq!(state.text, text);
    assert_eq!(state.dirty, dirty);
    assert!(!state.read_only);
    assert_eq!((state.undo_len, state.redo_len), (undo_len, redo_len));
}
