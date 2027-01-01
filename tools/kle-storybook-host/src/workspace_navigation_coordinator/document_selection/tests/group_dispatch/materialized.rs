use super::{BFixture, TestResult};
use crate::text_document_registry::direct_selection::fixture::{Layout, Payload, Records};
use crate::{DocumentState, FunctionalEditorHost, host::State};
use katana_language_editor::{
    editing::{ByteSelection, DocumentSnapshot},
    search::{SearchEngine, SearchOptions, SearchScope},
};
use std::rc::Rc;

pub(super) fn active(f: &BFixture, closed: Option<&FunctionalEditorHost>) -> TestResult {
    let position = Records::capture(&f.nav.registry)
        .active
        .ok_or("materialized active slot")?;
    check(f, position, closed)
}

pub(super) fn check(
    f: &BFixture,
    position: usize,
    closed: Option<&FunctionalEditorHost>,
) -> TestResult {
    let now = Records::capture(&f.nav.registry);
    let current = now.slots.get(position).ok_or("materialized current slot")?;
    let Payload::Text(host) = &current.payload else {
        return Err("materialized current slot must be Text".into());
    };
    fresh_current(&now, position, host);
    if let Some(old) = closed {
        fresh(host, old);
    }
    initial(host)
}

fn fresh_current(now: &Layout, position: usize, host: &FunctionalEditorHost) {
    for (index, slot) in now.slots.iter().enumerate() {
        if index != position {
            match &slot.payload {
                Payload::Unloaded => (),
                Payload::Text(other) => fresh(host, other),
            }
        }
    }
}

fn fresh(actual: &FunctionalEditorHost, other: &FunctionalEditorHost) {
    assert!(!Rc::ptr_eq(&actual.shared(), &other.shared()));
    assert!(!Rc::ptr_eq(
        &actual.effect_error_slot(),
        &other.effect_error_slot()
    ));
}

fn initial(host: &FunctionalEditorHost) -> TestResult {
    assert_eq!(
        host.state(),
        DocumentState {
            text: "disk".into(),
            selection: ByteSelection::new(4, 4),
            revision: 1,
            read_only: true,
            dirty: false,
            undo_len: 0,
            redo_len: 0,
        }
    );
    assert_eq!(host.last_effect_error(), None);
    assert_eq!(*host.effect_error_slot().borrow(), None);
    let shared = host.shared();
    let state = shared.borrow();
    assert_eq!(state.saved_revision, 1);
    assert_eq!(state.pending_save_revision, None);
    assert_eq!(state.latest_projection_revision, 0);
    assert_eq!(state.history.undo_len(), 0);
    assert_eq!(state.history.redo_len(), 0);
    search(&state)?;
    storage(&state);
    navigation(&state)
}

fn search(state: &State) -> TestResult {
    assert_eq!(state.search, Some(crate::search::SearchState::default()));
    assert!(!state.search_visible);
    assert_eq!(state.active_match, None);
    let snapshot = DocumentSnapshot::new("disk", ByteSelection::new(4, 4), 1, true)?;
    let expected =
        SearchEngine::search(&snapshot, "", SearchOptions::new(SearchScope::MarkdownText))?;
    assert_eq!(state.search_results, Some(expected));
    Ok(())
}

fn storage(state: &State) {
    assert_eq!(state.storage.text(), "disk");
    assert!(state.storage.can_save());
    assert!(state.storage.is_markdown_file());
    assert!(!state.storage.has_pending_save());
    assert!(!state.clipboard.has_pending_write());
}

fn navigation(state: &State) -> TestResult {
    assert_eq!(state.search_navigation.pending(), None);
    let mut actual = state.search_navigation.clone();
    let mut expected = crate::search_navigation::SearchNavigationState::default();
    expected.observe_content(state.snapshot().revision());
    actual.activate(&(0..0))?;
    expected.activate(&(0..0))?;
    crate::search_navigation::contract_tests::ScrollContract::assert_independent_intents(
        &actual, &expected,
    )?;
    Ok(())
}
