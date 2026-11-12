use katana_ui_core::egui::text_command_surface::{
    KucInteractionActionClass, KucInteractionLocatorError, KucInteractionSelector,
};

use super::support::{Session, input};
use super::{
    document::assert_document,
    search_input::{open_search, set_search_text},
};

#[test]
fn actual_kuc_search_navigation_and_replace_one_all_update_host() -> Result<(), String> {
    let mut session = Session::new("alpha / beta alpha / alpha", false)?;
    open_search(&mut session)?;
    set_search_text(&mut session, "query", "alpha")?;
    assert_document(
        &session,
        "alpha / beta alpha / alpha",
        (26, 26),
        1,
        (0, 0),
        false,
    )?;
    navigate_matches(&mut session)?;
    replace_current_and_remaining(&mut session)
}

#[test]
fn readonly_replace_all_locator_is_disabled_without_host_changes() -> Result<(), String> {
    let mut session = Session::new("alpha alpha", true)?;
    open_search(&mut session)?;
    let before = session.state();
    let mut observed = None;
    session.frame(input(Vec::new()), |locator| {
        observed = Some(locator.begin_click(KucInteractionSelector::new(
            "kle.search:replace-all",
            KucInteractionActionClass::SearchControl,
        )));
    })?;
    if !matches!(observed, Some(Err(KucInteractionLocatorError::Disabled))) {
        return Err("readonly replace-all was not reported disabled by KUC locator".into());
    }
    if session.state() != before {
        return Err("disabled readonly replacement changed host state".into());
    }
    Ok(())
}

#[test]
fn actual_kuc_replace_all_updates_document_and_history() -> Result<(), String> {
    let mut session = Session::new("alpha / alpha", false)?;
    open_search(&mut session)?;
    set_search_text(&mut session, "query", "alpha")?;
    let before = session.state();
    let event_start = session.forwarder.text_history.len();
    session.click("kle.search:next", KucInteractionActionClass::SearchControl)?;
    super::search_navigation::assert_navigation_result(
        &mut session,
        "2 of 2",
        &before,
        event_start,
    )?;
    set_search_text(&mut session, "replace", "omega")?;
    session.click(
        "kle.search:replace-all",
        KucInteractionActionClass::SearchControl,
    )?;
    assert_document(&session, "omega / omega", (13, 13), 2, (1, 0), true)?;
    session.assert_accesskit_text("omega / omega")
}

fn navigate_matches(session: &mut Session) -> Result<(), String> {
    for (control, summary) in [
        ("next", "2 of 3"),
        ("next", "3 of 3"),
        ("next", "1 of 3"),
        ("previous", "3 of 3"),
        ("previous", "2 of 3"),
    ] {
        let before = session.state();
        let event_start = session.forwarder.text_history.len();
        session.click(
            &format!("kle.search:{control}"),
            KucInteractionActionClass::SearchControl,
        )?;
        super::search_navigation::assert_navigation_result(session, summary, &before, event_start)?;
        assert_document(
            session,
            "alpha / beta alpha / alpha",
            (26, 26),
            1,
            (0, 0),
            false,
        )?;
    }
    Ok(())
}

fn replace_current_and_remaining(session: &mut Session) -> Result<(), String> {
    set_search_text(session, "replace", "omega")?;
    session.click(
        "kle.search:replace-one",
        KucInteractionActionClass::SearchControl,
    )?;
    assert_document(
        session,
        "alpha / beta omega / alpha",
        (26, 26),
        2,
        (1, 0),
        true,
    )?;
    session.assert_accesskit_text("alpha / beta omega / alpha")?;
    session.click(
        "kle.search:replace-all",
        KucInteractionActionClass::SearchControl,
    )?;
    assert_document(
        session,
        "omega / beta omega / omega",
        (26, 26),
        3,
        (2, 0),
        true,
    )?;
    session.assert_accesskit_text("omega / beta omega / omega")
}
