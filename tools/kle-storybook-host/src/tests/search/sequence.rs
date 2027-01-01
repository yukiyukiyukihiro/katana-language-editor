use super::{navigate, query, replace, replacement::assert_state};
use crate::host::{FunctionalEditorHost, State};
use katana_language_editor::editing::{ByteSelection, DocumentSnapshot};
use katana_ui_core::molecule::structured::{
    SearchNavigationDirection as Direction, SearchReplaceScope as Scope,
};

#[test]
fn replace_current_uses_nonzero_match_then_replace_all() -> Result<(), String> {
    let host = FunctionalEditorHost::with_document("語 語 語", false)
        .map_err(|error| error.to_string())?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    state
        .move_selection(ByteSelection::new(11, 4))
        .map_err(|error| error.to_string())?;
    let before = state.snapshot().clone();
    query(&mut state, "語")?;
    assert_eq!(state.active_match, Some(0));
    navigate(&mut state, Direction::Next)?;
    navigate(&mut state, Direction::Next)?;
    navigate(&mut state, Direction::Next)?;
    navigate(&mut state, Direction::Previous)?;
    assert_eq!(state.active_match, Some(2));
    assert_eq!(state.snapshot(), &before);
    replace_then_all(&mut state)?;
    assert_undo_redo(&mut state, &before)
}

fn replace_then_all(state: &mut State) -> Result<(), String> {
    replace(state, Scope::One, "X")?;
    assert_state(state, "語 語 X", ByteSelection::new(9, 4), 2, (1, 0), true);
    replace(state, Scope::All, "Y")?;
    assert_state(state, "Y Y X", ByteSelection::new(5, 2), 3, (2, 0), true);
    Ok(())
}

fn assert_undo_redo(state: &mut State, before: &DocumentSnapshot) -> Result<(), String> {
    state.undo().map_err(|error| error.to_string())?;
    assert_state(state, "語 語 X", ByteSelection::new(9, 4), 4, (1, 1), true);
    state.undo().map_err(|error| error.to_string())?;
    assert_state(state, before.text(), before.selection(), 5, (0, 2), true);
    state.redo().map_err(|error| error.to_string())?;
    assert_state(state, "語 語 X", ByteSelection::new(9, 4), 6, (1, 1), true);
    state.redo().map_err(|error| error.to_string())?;
    assert_state(state, "Y Y X", ByteSelection::new(5, 2), 7, (2, 0), true);
    Ok(())
}
