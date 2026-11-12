use egui::{Event, Key, Modifiers};
use katana_ui_core::molecule::{
    command_chrome::CommandChromeSearchEvent,
    structured::{SearchControlStripEvent, SearchNavigationDirection},
};

use super::search_input::{focus_query_for_regression, open_search, set_search_text};
use super::search_navigation::assert_navigation_result;
use super::support::{Session, input};

#[test]
fn focused_search_keys_move_once_in_each_direction() -> Result<(), String> {
    use SearchNavigationDirection::{Next, Previous};

    let mut session = Session::new("alpha\nbeta alpha\nalpha", false)?;
    open_search(&mut session)?;
    set_search_text(&mut session, "query", "alpha")?;
    focus_query_for_regression(&mut session)?;
    for (key, shift, direction, summary) in [
        (Key::Enter, false, Next, "2 of 3"),
        (Key::ArrowDown, false, Next, "3 of 3"),
        (Key::ArrowUp, false, Previous, "2 of 3"),
        (Key::Enter, true, Previous, "1 of 3"),
    ] {
        assert_key_navigation(&mut session, key, shift, direction, summary)?;
    }
    Ok(())
}

fn assert_key_navigation(
    session: &mut Session,
    key: Key,
    shift: bool,
    direction: SearchNavigationDirection,
    summary: &str,
) -> Result<(), String> {
    let before = session.state();
    let text_start = session.forwarder.text_history.len();
    let search_start = session.forwarder.search_history.len();
    for pressed in [true, false] {
        session.frame(input(vec![key_event(key, pressed, shift)]), |_| {})?;
    }
    assert_navigation_result(session, summary, &before, text_start)?;
    let events = &session.forwarder.search_history[search_start..];
    let expected = CommandChromeSearchEvent::Strip {
        event: SearchControlStripEvent::SearchNavigationRequested { direction },
    };
    if events != [expected] {
        return Err(format!(
            "search key {key:?} emitted unexpected events: {events:?}"
        ));
    }
    Ok(())
}

fn key_event(key: Key, pressed: bool, shift: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers {
            shift,
            ..Modifiers::default()
        },
    }
}
