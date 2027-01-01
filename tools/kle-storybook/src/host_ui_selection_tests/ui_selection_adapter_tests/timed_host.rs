#![cfg(test)]

use super::*;
use crate::functional_run::FunctionalRunState;
use katana_ui_core::egui::text_command_surface::KucUiSelectionAvailability;

const INITIAL_TEXT: &str = "seed";
const FOCUS_TIME: f64 = 1.0;
const SELECTION_TIME: f64 = 1.1;
const FIRST_TEXT_TIME: f64 = 2.0;
const RAPID_TEXT_TIME: f64 = 2.1;
const RAPID_UNDO_TIME: f64 = 2.2;
const RAPID_SECOND_UNDO_TIME: f64 = 2.3;
const STABLE_IDLE_TIME: f64 = 3.1;
const STABLE_TEXT_TIME: f64 = 3.2;
const STABLE_UNDO_TIME: f64 = 3.3;

fn input_at(time: f64, events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        time: Some(time),
        events,
        ..Default::default()
    }
}

fn frame(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<LeaseProvider>,
    time: f64,
    events: Vec<egui::Event>,
) -> TestResult {
    let input = input_at(time, events);
    let frame = render_frame(context, editor, input).map_err(std::io::Error::other)?;
    assert_eq!(
        frame.ui_selection_after_input().availability(),
        KucUiSelectionAvailability::FocusedEditable
    );
    Ok(())
}

fn focus(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<LeaseProvider>,
) -> TestResult {
    let input = input_at(FOCUS_TIME, Vec::new());
    let first = render_frame(context, editor, input).map_err(std::io::Error::other)?;
    let mut click = first
        .interaction_locator()
        .begin_text_selection()
        .map_err(|error| std::io::Error::other(format!("locator: {error:?}")))?;
    loop {
        let mut input = input_at(FOCUS_TIME, Vec::new());
        click
            .apply_to_raw_input_once(&mut input)
            .map_err(|error| std::io::Error::other(format!("input: {error:?}")))?;
        let next = render_frame(context, editor, input).map_err(std::io::Error::other)?;
        match click
            .advance(next.interaction_locator())
            .map_err(|error| std::io::Error::other(format!("advance: {error:?}")))?
        {
            Some(continuation) => click = continuation,
            None => break,
        }
    }
    let events = FunctionalRunState::select_all();
    frame(context, editor, SELECTION_TIME, events)
}

fn type_text(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<LeaseProvider>,
    time: f64,
    text: &str,
) -> TestResult {
    frame(
        context,
        editor,
        time,
        vec![egui::Event::Text(text.to_owned())],
    )
}

fn undo(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<LeaseProvider>,
    time: f64,
) -> TestResult {
    frame(
        context,
        editor,
        time,
        FunctionalRunState::key(egui::Key::Z, egui::Modifiers::COMMAND),
    )
}

fn setup() -> TestResult<(
    FunctionalEditorHost,
    EguiTextCommandSurfaceEditor<LeaseProvider>,
    egui::Context,
)> {
    let host = FunctionalEditorHost::with_document(INITIAL_TEXT, false)?;
    let mut editor = LeaseProvider::new(host.clone())
        .editor()
        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
    let context = context();
    focus(&context, &mut editor)?;
    assert_eq!(host.state().selection.range(), 0..INITIAL_TEXT.len());
    type_text(&context, &mut editor, FIRST_TEXT_TIME, "a")?;
    assert_eq!(host.state().text, "a");
    Ok((host, editor, context))
}

#[test]
fn timed_host_rapid_input_undo_restores_initial_body() -> TestResult {
    let (host, mut editor, context) = setup()?;
    type_text(&context, &mut editor, RAPID_TEXT_TIME, "b")?;
    assert_eq!(host.state().text, "ab");
    /* WHY: LeaseProvider 直結のadapterには時間ベースのworkspace履歴境界がないため、両方のUndo記録を保持する。 */
    undo(&context, &mut editor, RAPID_UNDO_TIME)?;
    assert_eq!(host.state().text, "a");
    undo(&context, &mut editor, RAPID_SECOND_UNDO_TIME)?;
    assert_eq!(host.state().text, INITIAL_TEXT);
    Ok(())
}

#[test]
fn timed_host_focused_idle_undo_restores_stable_body() -> TestResult {
    let (host, mut editor, context) = setup()?;
    frame(&context, &mut editor, STABLE_IDLE_TIME, Vec::new())?;
    assert_eq!(host.state().text, "a");
    type_text(&context, &mut editor, STABLE_TEXT_TIME, "b")?;
    assert_eq!(host.state().text, "ab");
    undo(&context, &mut editor, STABLE_UNDO_TIME)?;
    assert_eq!(host.state().text, "a");
    Ok(())
}
