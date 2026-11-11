use egui::{Event, Key, Modifiers, RawInput};
use katana_ui_core::text_surface::{TextSurfaceEvent, TextSurfaceHistoryOperation};

use super::{selection::select_all, support::Session};

const SEED: &str = "abcdef\nx\nabcdef";
const FIRST_LINE_END: usize = 6;

#[test]
fn undo_restores_short_line_cursor_after_stable_interval() -> Result<(), String> {
    let mut session = Session::new(SEED, false)?;
    move_to_short_line_end(&mut session)?;

    session.frame(timed_input(13.0, Vec::new()), |_| {})?;
    session.frame(timed_input(13.1, vec![Event::Text("?".to_owned())]), |_| {})?;
    assert_state(&session, "abcdef\nx?\nabcdef", (9, 9), 2, true)?;

    let pressed = send_history_key(&mut session, 13.2, true)?;
    let released = send_history_key(&mut session, 13.21, false)?;
    assert_single_undo_request(&pressed, &released)?;
    assert_state(&session, SEED, (8, 8), 3, true)?;
    send_key(&mut session, Key::ArrowDown, 13.4)?;
    assert_state(&session, SEED, (15, 15), 3, true)
}

#[test]
fn down_from_short_line_end_restores_long_line_preferred_column() -> Result<(), String> {
    let mut session = Session::new(SEED, false)?;
    move_to_short_line_end(&mut session)?;
    send_key(&mut session, Key::ArrowDown, 11.2)?;
    assert_state(&session, SEED, (15, 15), 1, false)
}

fn move_to_short_line_end(session: &mut Session) -> Result<(), String> {
    select_all(session)?;
    send_key(session, Key::ArrowLeft, 10.0)?;
    assert_state(session, SEED, (0, 0), 1, false)
        .map_err(|error| format!("collapse selection to start: {error}"))?;
    for index in 0..FIRST_LINE_END {
        send_key(session, Key::ArrowRight, 10.2 + index as f64 * 0.1)?;
    }
    assert_state(session, SEED, (FIRST_LINE_END, FIRST_LINE_END), 1, false)
        .map_err(|error| format!("move six positions on first line: {error}"))?;
    send_key(session, Key::ArrowDown, 11.0)?;
    assert_state(session, SEED, (8, 8), 1, false)
}

fn send_key(session: &mut Session, key: Key, time: f64) -> Result<(), String> {
    session.frame(timed_input(time, vec![key_event(key, true)]), |_| {})?;
    session.frame(
        timed_input(time + 0.01, vec![key_event(key, false)]),
        |_| {},
    )?;
    Ok(())
}

fn send_history_key(
    session: &mut Session,
    time: f64,
    pressed: bool,
) -> Result<Vec<TextSurfaceEvent>, String> {
    let before = session.forwarder.text_history.len();
    session.frame(timed_input(time, vec![history_event(pressed)]), |_| {})?;
    Ok(session.forwarder.text_history[before..].to_vec())
}

fn assert_single_undo_request(
    pressed: &[TextSurfaceEvent],
    released: &[TextSurfaceEvent],
) -> Result<(), String> {
    let requests = pressed
        .iter()
        .filter(|event| {
            matches!(
                event,
                TextSurfaceEvent::HistoryRequested(TextSurfaceHistoryOperation::Undo)
            )
        })
        .count();
    if requests == 1
        && !released
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::HistoryRequested(_)))
    {
        Ok(())
    } else {
        Err(format!(
            "expected one KUC Undo request on press and none on release: pressed={pressed:?}, released={released:?}"
        ))
    }
}

fn assert_state(
    session: &Session,
    text: &str,
    selection: (usize, usize),
    revision: u64,
    dirty: bool,
) -> Result<(), String> {
    let state = session.state();
    if state.text == text
        && (state.selection.anchor(), state.selection.focus()) == selection
        && state.revision == revision
        && state.dirty == dirty
    {
        Ok(())
    } else {
        Err(format!(
            "unexpected document state: text={:?}, selection={:?}, revision={}, dirty={}",
            state.text,
            (state.selection.anchor(), state.selection.focus()),
            state.revision,
            state.dirty
        ))
    }
}

fn timed_input(time: f64, events: Vec<Event>) -> RawInput {
    RawInput {
        time: Some(time),
        events,
        ..super::support::input(Vec::new())
    }
}

fn key_event(key: Key, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::default(),
    }
}

fn history_event(pressed: bool) -> Event {
    Event::Key {
        key: Key::Z,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers {
            command: true,
            ..Default::default()
        },
    }
}
