use egui::{Event, accesskit::Role};
use katana_ui_core::egui::text_command_surface::KucInteractionActionClass;

use super::support::{Session, input};

pub(super) fn open_search(session: &mut Session) -> Result<(), String> {
    session.click("search", KucInteractionActionClass::Toolbar)?;
    session.frame(input(Vec::new()), |_| {})?;
    for label in ["Find", "Replace with"] {
        session
            .accessibility()
            .assert_named(Role::TextInput, label)?;
    }
    for label in [
        "Replace current match",
        "Replace all matches",
        "Next match",
        "Previous match",
        "Close search",
    ] {
        session.accessibility().assert_named(Role::Button, label)?;
    }
    Ok(())
}

pub(super) fn set_search_text(
    session: &mut Session,
    control: &str,
    value: &str,
) -> Result<(), String> {
    let label = match control {
        "query" => {
            focus_search_query(session)?;
            "Find"
        }
        "replace" => {
            focus_replacement_by_tab(session)?;
            "Replace with"
        }
        _ => return Err(format!("unknown search field: {control:?}")),
    };
    select_search_query(session)?;
    let events_before = session.search_event_count();
    session.frame(input(vec![Event::Text(value.to_owned())]), |_| {})?;
    if session.search_event_count() == events_before {
        return Err(format!(
            "typing into {label:?} emitted no KUC search event: {:?}",
            session.last_frame_events()
        ));
    }
    session.frame(input(Vec::new()), |_| {})?;
    session.accessibility().assert_field(label, value)
}

pub(super) fn replace_search_query(session: &mut Session, value: &str) -> Result<(), String> {
    focus_search_query(session)?;
    select_search_query(session)?;
    let events_before = session.search_event_count();
    session.frame(input(vec![Event::Text(value.to_owned())]), |_| {})?;
    if session.search_event_count() == events_before {
        return Err("replacing the Find query emitted no KUC search event".into());
    }
    session.frame(input(Vec::new()), |_| {})?;
    session.accessibility().assert_field("Find", value)
}

pub(super) fn select_search_query(session: &mut Session) -> Result<(), String> {
    session.frame(input(vec![select_all_key(true)]), |_| {})?;
    session.frame(input(vec![select_all_key(false)]), |_| {})?;
    Ok(())
}

pub(super) fn focus_query_for_regression(session: &mut Session) -> Result<(), String> {
    focus_search_query(session)
}

pub(super) fn search_key(key: egui::Key, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::default(),
    }
}

fn select_all_key(pressed: bool) -> Event {
    Event::Key {
        key: egui::Key::A,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers {
            command: true,
            ..Default::default()
        },
    }
}

fn focus_replacement_by_tab(session: &mut Session) -> Result<(), String> {
    let mut observations = Vec::new();
    for _ in 0..20 {
        session.frame(input(vec![tab_key(true)]), |_| {})?;
        session.frame(input(vec![tab_key(false)]), |_| {})?;
        let focus = session.accesskit_focus();
        observations.push(format!(
            "passes={}, focus={focus:?}",
            session.last_frame_passes()
        ));
        if focus == Some((Role::TextInput, Some("Replace with"))) {
            return Ok(());
        }
    }
    Err(format!(
        "bounded Tab navigation did not focus AX Replace with input: {observations:?}"
    ))
}

fn tab_key(pressed: bool) -> Event {
    Event::Key {
        key: egui::Key::Tab,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers {
            shift: true,
            ..Default::default()
        },
    }
}

fn focus_search_query(session: &mut Session) -> Result<(), String> {
    let mut result = None;
    session.frame(input(Vec::new()), |locator| {
        result = Some(locator.begin_search_trace())
    })?;
    let mut focus = result
        .ok_or("KUC did not provide a query focus trace")?
        .map_err(|error| format!("KUC query focus: {error}"))?;
    let mut raw = input(Vec::new());
    focus
        .apply_to_raw_input_once(&mut raw)
        .map_err(|error| error.to_string())?;
    session.frame(raw, |_| {})?;
    if session.accesskit_focus() != Some((Role::TextInput, Some("Find"))) {
        return Err(format!(
            "query trace did not focus AX Find input: {:?}",
            session.accesskit_focus()
        ));
    }
    Ok(())
}
