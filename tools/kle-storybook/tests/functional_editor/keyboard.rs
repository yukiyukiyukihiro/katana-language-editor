mod input;
mod selection_direction;

use egui::Key;
use katana_ui_core::{atom::TextAreaEvent, text_surface::TextSurfaceEvent};

use super::document::assert_document;
use input::{press_release, selected_key};

type KeyCase = (&'static str, fn() -> Result<(), String>);

const CASES: [KeyCase; 10] = [
    (
        "enter replaces selection with newline",
        enter_replaces_selection,
    ),
    ("backspace deletes selection", backspace_deletes_selection),
    ("delete deletes selection", delete_deletes_selection),
    ("home moves caret", home_moves_caret),
    ("end moves caret", end_moves_caret),
    (
        "home delete removes next character",
        home_delete_removes_next,
    ),
    (
        "end backspace removes previous character",
        end_backspace_removes_previous,
    ),
    ("end delete is a no-op", end_delete_is_noop),
    ("arrow keys collapse selection", arrows_collapse_selection),
    ("backspace uses UTF-8 byte selection", japanese_backspace),
];

#[test]
fn standard_keyboard_edits_preserve_renderer_semantics() -> Result<(), String> {
    let mut failures = Vec::new();
    for (name, run) in CASES {
        if let Err(error) = run() {
            failures.push(format!("{name}: {error}"));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "keyboard regression failures:\n{}",
            failures.join("\n")
        ))
    }
}

#[test]
fn enter_is_a_document_newline_not_a_submit_action() -> Result<(), String> {
    enter_replaces_selection()
}

#[test]
fn shift_enter_is_also_a_document_newline() -> Result<(), String> {
    let mut session = super::support::Session::new("seed", false)?;
    super::selection::select_all(&mut session)?;
    let events =
        input::press_release_with_modifiers(&mut session, Key::Enter, egui::Modifiers::SHIFT)?;
    assert_change_then_selection(&events, "\n", (1, 1))?;
    assert_document(&session, "\n", (1, 1), 2, (1, 0), true)?;
    session.assert_accesskit_text("\n")
}

fn enter_replaces_selection() -> Result<(), String> {
    let (mut session, events) = selected_key("seed", Key::Enter)?;
    assert_change_then_selection(&events, "\n", (1, 1))?;
    assert_document(&session, "\n", (1, 1), 2, (1, 0), true)?;
    session.assert_accesskit_text("\n")
}

fn backspace_deletes_selection() -> Result<(), String> {
    delete_selected(Key::Backspace)
}

fn delete_deletes_selection() -> Result<(), String> {
    delete_selected(Key::Delete)
}

fn delete_selected(key: Key) -> Result<(), String> {
    let (mut session, events) = selected_key("seed", key)?;
    assert_change_then_selection(&events, "", (0, 0))?;
    assert_document(&session, "", (0, 0), 2, (1, 0), true)?;
    session.assert_accesskit_text("")
}

fn home_moves_caret() -> Result<(), String> {
    let (mut session, events) = selected_key("seed", Key::Home)?;
    assert_selection_only(&events, (0, 0))?;
    assert_document(&session, "seed", (0, 0), 1, (0, 0), false)?;
    session.assert_accesskit_text("seed")
}

fn end_moves_caret() -> Result<(), String> {
    let (mut session, events) = selected_key("seed", Key::End)?;
    assert_selection_only(&events, (4, 4))?;
    assert_document(&session, "seed", (4, 4), 1, (0, 0), false)?;
    session.assert_accesskit_text("seed")
}

fn home_delete_removes_next() -> Result<(), String> {
    let (mut session, _) = selected_key("seed", Key::Home)?;
    let events = press_release(&mut session, Key::Delete)?;
    assert_change_then_selection(&events, "eed", (0, 0))?;
    assert_document(&session, "eed", (0, 0), 2, (1, 0), true)?;
    session.assert_accesskit_text("eed")
}

fn end_backspace_removes_previous() -> Result<(), String> {
    let (mut session, _) = selected_key("seed", Key::End)?;
    let events = press_release(&mut session, Key::Backspace)?;
    assert_change_then_selection(&events, "see", (3, 3))?;
    assert_document(&session, "see", (3, 3), 2, (1, 0), true)?;
    session.assert_accesskit_text("see")
}

fn end_delete_is_noop() -> Result<(), String> {
    let (mut session, _) = selected_key("seed", Key::End)?;
    let events = press_release(&mut session, Key::Delete)?;
    assert_no_mutation(&events)?;
    assert_document(&session, "seed", (4, 4), 1, (0, 0), false)?;
    session.assert_accesskit_text("seed")
}

fn arrows_collapse_selection() -> Result<(), String> {
    for (key, caret) in [(Key::ArrowLeft, 0), (Key::ArrowRight, 4)] {
        let (mut session, events) = selected_key("seed", key)?;
        assert_selection_only(&events, (caret, caret))?;
        assert_document(&session, "seed", (caret, caret), 1, (0, 0), false)?;
        session.assert_accesskit_text("seed")?;
    }
    Ok(())
}

fn japanese_backspace() -> Result<(), String> {
    let (mut session, _) = selected_key("日本語⭐️", Key::End)?;
    let events = press_release(&mut session, Key::Backspace)?;
    assert_change_then_selection(&events, "日本語", (9, 9))?;
    assert_document(&session, "日本語", (9, 9), 2, (1, 0), true)?;
    session.assert_accesskit_text("日本語")
}

fn assert_change_then_selection(
    events: &[TextSurfaceEvent],
    text: &str,
    selection: (usize, usize),
) -> Result<(), String> {
    let change = events.iter().rposition(|event| {
        matches!(event,
        TextSurfaceEvent::TextArea(TextAreaEvent::Change(value)) if value == text)
    });
    let selected = events.iter().rposition(|event| {
        matches!(event,
        TextSurfaceEvent::SelectionChanged { selection_start, selection_end }
            if (*selection_start, *selection_end) == selection)
    });
    if !matches!((change, selected), (Some(change), Some(selected)) if selected > change) {
        return Err(format!(
            "expected final Change then SelectionChanged {selection:?}: {events:?}"
        ));
    }
    Ok(())
}

fn assert_selection_only(
    events: &[TextSurfaceEvent],
    selection: (usize, usize),
) -> Result<(), String> {
    let selected = events.iter().any(|event| {
        matches!(event,
        TextSurfaceEvent::SelectionChanged { selection_start, selection_end }
            if (*selection_start, *selection_end) == selection)
    });
    if selected
        && !events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::TextArea(TextAreaEvent::Change(_))))
    {
        Ok(())
    } else {
        Err(format!(
            "expected selection notification {selection:?} without Change: {events:?}"
        ))
    }
}

fn assert_no_mutation(events: &[TextSurfaceEvent]) -> Result<(), String> {
    if events
        .iter()
        .any(|event| matches!(event, TextSurfaceEvent::TextArea(TextAreaEvent::Change(_))))
    {
        return Err(format!("no-op key changed text: {events:?}"));
    }
    Ok(())
}
