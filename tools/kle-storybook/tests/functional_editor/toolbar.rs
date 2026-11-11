use katana_ui_core::egui::text_command_surface::{
    KucInteractionActionClass, KucInteractionLocatorError, KucInteractionSelector,
};

use super::support::{Session, input};
use super::{document::assert_document, selection::select_all};

#[test]
fn undo_is_disabled_without_history_and_accessibility_matches_host() -> Result<(), String> {
    let mut session = Session::new("**one**", false)?;
    let before = session.state();
    let mut observed = None;
    session.frame(input(Vec::new()), |locator| {
        observed = Some(locator.begin_click(KucInteractionSelector::new(
            "undo",
            KucInteractionActionClass::Toolbar,
        )));
    })?;
    if !matches!(observed, Some(Err(KucInteractionLocatorError::Disabled))) {
        return Err("undo without history was not reported disabled by KUC locator".into());
    }
    if session.state() != before {
        return Err("disabled undo changed host state".into());
    }
    session.assert_accesskit_text(&before.text)
}

#[test]
fn actual_kuc_bold_uses_selected_text_then_undo_redo() -> Result<(), String> {
    let mut session = Session::new("日本語⭐️", false)?;
    select_all(&mut session)?;
    session.click("bold", KucInteractionActionClass::FloatingToolbar)?;
    assert_document(&session, "**日本語⭐️**", (2, 17), 2, (1, 0), true)?;
    session.assert_accesskit_text("**日本語⭐️**")?;
    session.click("undo", KucInteractionActionClass::Toolbar)?;
    assert_document(&session, "日本語⭐️", (0, 15), 3, (0, 1), true)?;
    session.assert_accesskit_text("日本語⭐️")?;
    session.click("redo", KucInteractionActionClass::Toolbar)?;
    assert_document(&session, "**日本語⭐️**", (2, 17), 4, (1, 0), true)?;
    session.assert_accesskit_text("**日本語⭐️**")
}

#[test]
fn actual_kuc_floating_bold_applies_through_host_effect() -> Result<(), String> {
    let mut session = Session::new("日本語⭐️", false)?;
    select_all(&mut session)?;
    let before = session.forwarder.command_activations("bold");
    session.click("bold", KucInteractionActionClass::FloatingToolbar)?;
    let after = session.forwarder.command_activations("bold");
    if after != (before.0, before.1 + 1) {
        return Err(format!(
            "typed Bold activations (primary, floating) differed: before={before:?}, after={after:?}; primary={:?}, floating={:?}",
            session.forwarder.toolbar_history, session.forwarder.floating_history
        ));
    }
    assert_document(&session, "**日本語⭐️**", (2, 17), 2, (1, 0), true)?;
    session.assert_accesskit_text("**日本語⭐️**")
}
