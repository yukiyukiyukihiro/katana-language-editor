use egui::{Event, Key, Modifiers};
use katana_ui_core::text_surface::TextSurfaceEvent;

use super::super::{body_input::send, selection::select_all, support::Session};

pub(super) fn selected_key(
    text: &str,
    key: Key,
) -> Result<(Session, Vec<TextSurfaceEvent>), String> {
    let mut session = Session::new(text, false)?;
    select_all(&mut session)?;
    let events = press_release(&mut session, key)?;
    Ok((session, events))
}

pub(super) fn press_release(
    session: &mut Session,
    key: Key,
) -> Result<Vec<TextSurfaceEvent>, String> {
    press_release_with_modifiers(session, key, Modifiers::default())
}

pub(super) fn press_release_with_modifiers(
    session: &mut Session,
    key: Key,
    modifiers: Modifiers,
) -> Result<Vec<TextSurfaceEvent>, String> {
    let pressed = send(session, key_event(key, true, modifiers))?;
    let released = send(session, key_event(key, false, modifiers))?;
    Ok(pressed.into_iter().chain(released).collect())
}

fn key_event(key: Key, pressed: bool, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    }
}
