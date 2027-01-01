use egui::Event;
use katana_ui_core::egui::text_command_surface::KucOpaqueTextSelectionContinuation;

use super::support::{Session, input};

pub(super) fn select_all(session: &mut Session) -> Result<(), String> {
    focus_text(session)?;
    session.frame(input(vec![key_a(true)]), |_| {})?;
    session.frame(input(vec![key_a(false)]), |_| {})?;
    let state = session.state();
    if state.selection.anchor() != 0 || state.selection.focus() != state.text.len() {
        return Err(format!(
            "KUC select-all produced unexpected selection: {state:?}"
        ));
    }
    Ok(())
}

pub(super) fn focus_text(session: &mut Session) -> Result<(), String> {
    let mut step = Some(begin_focus(session)?);
    for _ in 0..5 {
        let Some(current) = step.take() else {
            return Ok(());
        };
        step = advance_focus(session, current)?;
    }
    match step {
        None => Ok(()),
        Some(_) => Err("KUC text-focus continuation exceeded five frames".into()),
    }
}

fn begin_focus(session: &mut Session) -> Result<KucOpaqueTextSelectionContinuation, String> {
    let mut result = None;
    session.frame(input(Vec::new()), |locator| {
        result = Some(locator.begin_text_focus())
    })?;
    result
        .ok_or("KUC text-focus locator was not observed")?
        .map_err(|error| error.to_string())
}

fn advance_focus(
    session: &mut Session,
    mut current: KucOpaqueTextSelectionContinuation,
) -> Result<Option<KucOpaqueTextSelectionContinuation>, String> {
    let mut raw = input(Vec::new());
    current
        .apply_to_raw_input_once(&mut raw)
        .map_err(|error| error.to_string())?;
    let mut result = None;
    session.frame(raw, |locator| result = Some(current.advance(locator)))?;
    result
        .ok_or("KUC text-focus continuation was not observed")?
        .map_err(|error| error.to_string())
}

fn key_a(pressed: bool) -> Event {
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
