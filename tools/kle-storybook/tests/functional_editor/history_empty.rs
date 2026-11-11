use egui::{Event, Key, Modifiers};
use katana_ui_core::text_surface::{TextSurfaceEvent, TextSurfaceHistoryOperation};

use super::{body_input, document::assert_document, support::Session};

#[test]
fn empty_undo_shortcut_requests_history_without_changing_host_or_accessibility()
-> Result<(), String> {
    let mut session = body_input::focused_body()?;
    assert_history_shortcut_is_noop(&mut session, false, TextSurfaceHistoryOperation::Undo)
}

#[test]
fn empty_redo_shortcut_requests_history_without_changing_host_or_accessibility()
-> Result<(), String> {
    let mut session = body_input::focused_body()?;
    assert_history_shortcut_is_noop(&mut session, true, TextSurfaceHistoryOperation::Redo)
}

fn assert_history_shortcut_is_noop(
    session: &mut Session,
    shift: bool,
    operation: TextSurfaceHistoryOperation,
) -> Result<(), String> {
    let before = session.state();
    let pressed = body_input::send(session, history_key(true, shift))?;
    let released = body_input::send(session, history_key(false, shift))?;
    assert_single_request(&pressed, &released, operation)?;
    if session.state() != before {
        return Err(format!(
            "empty {operation:?} changed host state: before={before:?}, after={:?}",
            session.state()
        ));
    }
    assert_document(session, "seed", (0, 4), 1, (0, 0), false)?;
    session.assert_accesskit_text("seed")
}

fn assert_single_request(
    pressed: &[TextSurfaceEvent],
    released: &[TextSurfaceEvent],
    operation: TextSurfaceHistoryOperation,
) -> Result<(), String> {
    let requested = pressed
        .iter()
        .filter(|event| matches!(event, TextSurfaceEvent::HistoryRequested(found) if *found == operation))
        .count();
    if requested != 1
        || released
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::HistoryRequested(_)))
    {
        return Err(format!(
            "expected one KUC {operation:?} request on key press and none on release: pressed={pressed:?}, released={released:?}"
        ));
    }

    Ok(())
}

fn history_key(pressed: bool, shift: bool) -> Event {
    Event::Key {
        key: Key::Z,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers {
            command: true,
            shift,
            ..Default::default()
        },
    }
}
