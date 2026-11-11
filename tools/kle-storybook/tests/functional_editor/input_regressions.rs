use egui::{Event, ImeEvent};

use super::body_input::{
    INSERTED, ORIGINAL, assert_cancel, assert_committed, assert_ime_commit, assert_preedit,
    assert_unchanged, focused_body, preedit, send,
};

#[test]
fn actual_kuc_body_text_replaces_selection_with_final_byte_caret() -> Result<(), String> {
    let mut session = focused_body()?;
    let events = send(&mut session, Event::Text(INSERTED.to_owned()))?;
    assert_committed(&mut session, &events)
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
    let mut session = focused_body()?;
    let events = send(&mut session, preedit(INSERTED))?;
    assert_preedit(&events)?;
    assert_unchanged(&session)?;
    let committed = send(
        &mut session,
        Event::Ime(ImeEvent::Commit(INSERTED.to_owned())),
    )?;
    assert_ime_commit(&committed)?;
    assert_committed(&mut session, &committed)
}
