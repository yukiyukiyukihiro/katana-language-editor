use super::support::{Snapshot, command_z, frame, setup_typed};
use egui::{Context, Event, Id, Key, Modifiers, text_selection::CCursorRange};

fn cursor_at(index: usize) -> CCursorRange {
    CCursorRange::one(egui::text::CCursor::new(index))
}

fn assert_state(
    snapshot: &Snapshot,
    text: &str,
    cursor: CCursorRange,
    can_undo: bool,
    can_redo: bool,
) {
    assert_eq!(snapshot.text, text);
    assert_eq!(snapshot.cursor, cursor);
    assert!(snapshot.has_focus);
    assert_eq!(snapshot.can_undo, can_undo);
    assert_eq!(snapshot.can_redo, can_redo);
}

fn command_shift_z() -> Event {
    Event::Key {
        key: Key::Z,
        physical_key: Some(Key::Z),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::SHIFT | Modifiers::COMMAND,
    }
}

#[test]
fn same_frame_text_then_undo_before_stabilization_redoes_inserted_text() -> Result<(), String> {
    let ctx = Context::default();
    let id = Id::new("same-frame-undo-before-stable");
    let mut text = String::new();
    setup_typed(&ctx, id, &mut text)?;

    let undone = frame(
        &ctx,
        id,
        &mut text,
        2.1,
        vec![Event::Text("b".to_owned()), command_z()],
    )?;
    assert_state(&undone, "", cursor_at(0), false, true);

    let redone = frame(&ctx, id, &mut text, 2.2, vec![command_shift_z()])?;
    assert_state(&redone, "ab", cursor_at(2), true, false);
    Ok(())
}

#[test]
fn same_frame_text_then_undo_after_focused_idle_restores_typed_text() -> Result<(), String> {
    let ctx = Context::default();
    let id = Id::new("same-frame-undo-after-stable");
    let mut text = String::new();
    setup_typed(&ctx, id, &mut text)?;

    let stable = frame(&ctx, id, &mut text, 3.0, Vec::new())?;
    assert_state(&stable, "a", cursor_at(1), true, false);

    let undone = frame(
        &ctx,
        id,
        &mut text,
        3.1,
        vec![Event::Text("b".to_owned()), command_z()],
    )?;
    assert_state(&undone, "a", cursor_at(1), true, true);

    let redone = frame(&ctx, id, &mut text, 3.2, vec![command_shift_z()])?;
    assert_state(&redone, "ab", cursor_at(2), true, false);
    Ok(())
}
