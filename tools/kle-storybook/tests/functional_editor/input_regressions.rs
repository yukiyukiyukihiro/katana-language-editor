use egui::{Event, ImeEvent};
use katana_ui_core::{atom::TextAreaEvent, text_surface::TextSurfaceEvent};

use super::body_input::{
    INSERTED, ORIGINAL, assert_cancel, assert_committed, assert_preedit, assert_unchanged,
    final_change, focused_body, preedit, send,
};

const INSERTED_WITH_ZWJ: &str = "日本語⭐️👩‍💻";

#[test]
fn actual_kuc_body_text_replaces_selection_with_final_byte_caret() -> Result<(), String> {
    let mut session = focused_body()?;
    let events = send(&mut session, Event::Text(INSERTED.to_owned()))?;
    assert_committed(&mut session, &events, INSERTED)
}

#[test]
fn actual_kuc_body_ime_preedit_cancel_preserves_document_and_history() -> Result<(), String> {
    let mut session = focused_body()?;
    let events = send(&mut session, preedit(INSERTED))?;
    assert_preedit(&events)?;
    assert_unchanged(&session)?;
    let cancelled = send(&mut session, preedit(""))?;
    assert_cancel(&cancelled)?;
    assert_unchanged(&session)?;
    session.assert_accesskit_text(ORIGINAL)
}

#[test]
fn actual_kuc_body_ime_commit_requires_change_and_final_selection() -> Result<(), String> {
    for text in [INSERTED, INSERTED_WITH_ZWJ] {
        verify_ime_commit(text)?;
    }
    Ok(())
}

fn verify_ime_commit(text: &str) -> Result<(), String> {
    let mut session = focused_body()?;
    let events = send(&mut session, preedit(text))?;
    assert_preedit(&events)?;
    assert_unchanged(&session)?;
    let committed = send(&mut session, Event::Ime(ImeEvent::Commit(text.to_owned())))?;
    assert_ime_commit(&committed, text)?;
    assert_committed(&mut session, &committed, text)
}

fn assert_ime_commit(events: &[TextSurfaceEvent], expected: &str) -> Result<(), String> {
    let mut commits = events
        .iter()
        .enumerate()
        .filter_map(|(index, event)| match event {
            TextSurfaceEvent::TextArea(TextAreaEvent::ImeCommit(value)) => {
                Some((index, value.as_str()))
            }
            _ => None,
        });
    let commit = commits.next();
    let change = final_change(events).map(|(index, _)| index);
    if commits.next().is_some()
        || !matches!((commit, change), (Some((index, value)), Some(change)) if value == expected && index < change)
    {
        return Err(format!(
            "expected one exact IME commit before authoritative Change: {events:?}"
        ));
    }
    Ok(())
}
