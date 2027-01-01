use super::{navigate, query, replace};
use crate::host::{FunctionalEditorHost, State};
use katana_language_editor::editing::ByteSelection;
use katana_ui_core::molecule::structured::{
    SearchNavigationDirection as Direction, SearchReplaceScope as Scope,
};

#[test]
fn one_shot_current_and_all_preserve_unicode_endpoints_and_undo_redo() -> Result<(), String> {
    for (scope, expected_text, expected_selection) in [
        (Scope::One, "日x本⭐️", ByteSelection::new(10, 4)),
        (Scope::All, "日⭐️本⭐️", ByteSelection::new(12, 6)),
    ] {
        let host = FunctionalEditorHost::with_document("日x本x", false)
            .map_err(|error| error.to_string())?;
        let shared = host.shared();
        let mut state = shared.borrow_mut();
        state
            .move_selection(ByteSelection::new(8, 4))
            .map_err(|error| error.to_string())?;
        let before = state.snapshot().clone();
        query(&mut state, "x")?;
        navigate(&mut state, Direction::Next)?;
        assert_eq!(state.snapshot(), &before);
        replace(&mut state, scope, "⭐️")?;
        assert_state(&state, expected_text, expected_selection, 2, (1, 0), true);
        state.undo().map_err(|error| error.to_string())?;
        assert_state(&state, "日x本x", before.selection(), 3, (0, 1), true);
        state.redo().map_err(|error| error.to_string())?;
        assert_state(&state, expected_text, expected_selection, 4, (1, 0), true);
    }
    Ok(())
}

#[test]
fn same_text_and_no_match_replacement_keep_clean_state_and_history() -> Result<(), String> {
    for (query_text, scope, replacement) in [
        ("match", Scope::One, "match"),
        ("match", Scope::All, "match"),
        ("missing", Scope::All, "⭐️"),
    ] {
        let host = FunctionalEditorHost::with_document("match elsewhere", false)
            .map_err(|error| error.to_string())?;
        let shared = host.shared();
        let mut state = shared.borrow_mut();
        state
            .move_selection(ByteSelection::new(15, 8))
            .map_err(|error| error.to_string())?;
        query(&mut state, query_text)?;
        replace(&mut state, scope, replacement)?;
        assert_state(
            &state,
            "match elsewhere",
            ByteSelection::new(15, 8),
            1,
            (0, 0),
            false,
        );
    }
    Ok(())
}

#[test]
fn same_text_and_no_match_events_preserve_existing_redo() -> Result<(), String> {
    for (query_text, replacement, scope) in [
        ("match", "match", Scope::One),
        ("match", "match", Scope::All),
        ("missing", "⭐️", Scope::All),
    ] {
        let mut state = state_with_redo()?;
        query(&mut state, query_text)?;
        let before = state.snapshot().clone();
        replace(&mut state, scope, replacement)?;
        assert_eq!(state.snapshot(), &before);
        assert_preserved_redo(&mut state)?;
    }
    Ok(())
}

fn assert_preserved_redo(state: &mut State) -> Result<(), String> {
    assert_state(
        state,
        "match elsewhere",
        ByteSelection::new(15, 8),
        4,
        (1, 1),
        true,
    );
    state.redo().map_err(|error| error.to_string())?;
    assert_state(
        state,
        "match someplace",
        ByteSelection::new(15, 8),
        5,
        (2, 0),
        true,
    );
    Ok(())
}

fn state_with_redo() -> Result<State, String> {
    let host = FunctionalEditorHost::with_document("other elsewhere", false)
        .map_err(|error| error.to_string())?;
    let mut state = host.shared().borrow().clone();
    state
        .move_selection(ByteSelection::new(15, 8))
        .map_err(|error| error.to_string())?;
    query(&mut state, "other")?;
    replace(&mut state, Scope::One, "match")?;
    query(&mut state, "elsewhere")?;
    replace(&mut state, Scope::One, "someplace")?;
    state.undo().map_err(|error| error.to_string())?;
    assert_state(
        &state,
        "match elsewhere",
        ByteSelection::new(15, 8),
        4,
        (1, 1),
        true,
    );
    Ok(state)
}

pub(super) fn assert_state(
    state: &State,
    text: &str,
    selection: ByteSelection,
    revision: u64,
    history: (usize, usize),
    dirty: bool,
) {
    assert_eq!(state.snapshot().text(), text);
    assert_eq!(state.snapshot().selection(), selection);
    assert_eq!(state.snapshot().revision(), revision);
    assert_eq!(
        (state.history.undo_len(), state.history.redo_len()),
        history
    );
    assert_eq!(state.is_dirty(), dirty);
}
