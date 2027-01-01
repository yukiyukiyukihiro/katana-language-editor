use egui::{Event, accesskit::Role};
use katana_language_editor::markdown::MarkdownOperation;
use katana_ui_core::{
    egui::text_command_surface::KucInteractionActionClass as Class,
    molecule::selection::ContextMenuEvent,
};

use super::{
    authoring_fixtures::{AuthoringCase, TEXT},
    support::{Session, input},
};

pub(super) fn activate(session: &mut Session, case: &AuthoringCase) -> Result<(), String> {
    let before = session.state();
    let observed_before = session.forwarder.context_history.len();
    open_root(session)?;
    session.click("edit", Class::ContextMenuItem)?;
    if matches!(case.operation, MarkdownOperation::CodeBlock(_)) {
        session.click("code_block", Class::ContextMenuItem)?;
    }
    if session.state() != before {
        return Err(format!(
            "opening context branches changed document: before={before:?}, after={:?}",
            session.state()
        ));
    }
    session.assert_accesskit_text(TEXT)?;
    session.click(case.id, Class::ContextMenuItem)?;
    assert_one_selection(session, observed_before, case.id)
}

pub(super) fn open_root(session: &mut Session) -> Result<(), String> {
    if session.accesskit_focus() != Some((Role::MultilineTextInput, Some("KLE functional editor")))
    {
        return Err(format!(
            "context shortcut requires actual body focus: {:?}",
            session.accesskit_focus()
        ));
    }
    let since = session.forwarder.context_history.len();
    session.frame(input(vec![shift_f10(true)]), |_| {})?;
    session.frame(input(vec![shift_f10(false)]), |_| {})?;
    let opened = session
        .forwarder
        .context_history
        .iter()
        .skip(since)
        .any(|event| matches!(event, ContextMenuEvent::Opened { .. }));
    if !opened {
        return Err(format!(
            "Shift+F10 did not emit typed context Opened: {:?}",
            session.forwarder.context_history
        ));
    }
    Ok(())
}

fn shift_f10(pressed: bool) -> Event {
    Event::Key {
        key: egui::Key::F10,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers {
            shift: true,
            ..Default::default()
        },
    }
}

fn assert_one_selection(session: &Session, since: usize, expected: &str) -> Result<(), String> {
    let commands: Vec<_> = session
        .forwarder
        .context_history
        .iter()
        .skip(since)
        .filter_map(|event| match event {
            ContextMenuEvent::ItemSelected { command, .. } => Some(command.as_str()),
            _ => None,
        })
        .collect();
    if commands.len() != 1 || commands.first().copied() != Some(expected) {
        return Err(format!(
            "typed context ItemSelected differed: expected exactly [{expected:?}], actual={commands:?}; events={:?}",
            session.forwarder.context_history
        ));
    }
    Ok(())
}
