use katana_ui_core::egui::text_command_surface::{
    KucInteractionActionClass as Class, KucInteractionLocatorError, KucInteractionSelector,
};

use super::{
    document::assert_document,
    search_input::{open_search, set_search_text},
    support::{Session, input},
};

#[test]
fn actual_kuc_closed_search_opens_types_closes_and_reopens_with_query() -> Result<(), String> {
    let mut session = Session::new("alpha / alpha", false)?;
    let initial = session.state();
    assert_closed(&mut session)?;
    open_search(&mut session)?;
    set_search_text(&mut session, "query", "alpha")?;
    session.click("kle.search:close", Class::SearchControl)?;
    assert_closed(&mut session)?;
    if session.state() != initial {
        return Err(format!(
            "search lifecycle changed document state: {:?}",
            session.state()
        ));
    }
    open_search(&mut session)?;
    session.accessibility().assert_field("Find", "alpha")?;
    let before_navigation = session.state();
    let event_start = session.forwarder.text_history.len();
    session.click("kle.search:next", Class::SearchControl)?;
    super::search_navigation::assert_navigation_result(
        &mut session,
        "2 of 2",
        &before_navigation,
        event_start,
    )?;
    assert_document(&session, "alpha / alpha", (13, 13), 1, (0, 0), false)?;
    session.assert_accesskit_text("alpha / alpha")
}

fn assert_closed(session: &mut Session) -> Result<(), String> {
    let mut observations = Vec::new();
    session.frame(input(Vec::new()), |locator| {
        for (id, class) in [
            ("kle.search:query", Class::TextInput),
            ("kle.search:next", Class::SearchControl),
            ("kle.search:replace-one", Class::SearchControl),
            ("kle.search:replace-all", Class::SearchControl),
            ("kle.search:close", Class::SearchControl),
        ] {
            let result = locator.begin_click(KucInteractionSelector::new(id, class));
            observations.push((id, result.err()));
        }
    })?;
    if observations
        .iter()
        .any(|(_, error)| *error != Some(KucInteractionLocatorError::Missing))
    {
        return Err(format!(
            "closed search locator results differed: {observations:?}"
        ));
    }
    session.accessibility().assert_absent("Find")?;
    session.accessibility().assert_absent("Replace with")
}
