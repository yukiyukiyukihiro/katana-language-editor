use super::support::TestResult;
use crate::{DocumentState, FunctionalEditorHost, host::State};
use std::{cell::RefCell, rc::Rc};

pub(super) struct HostCapture {
    host: FunctionalEditorHost,
    document: DocumentState,
    state: State,
    effect: Rc<RefCell<Option<String>>>,
    effect_value: Option<String>,
}

impl HostCapture {
    pub fn new(host: &FunctionalEditorHost) -> Self {
        Self {
            host: host.clone(),
            document: host.state(),
            state: host.shared().borrow().clone(),
            effect: host.effect_error_slot(),
            effect_value: host.last_effect_error(),
        }
    }

    pub fn unchanged(&self, actual: &FunctionalEditorHost) -> TestResult {
        assert!(Rc::ptr_eq(&self.host.shared(), &actual.shared()));
        assert!(Rc::ptr_eq(&self.effect, &actual.effect_error_slot()));
        assert_eq!(actual.last_effect_error(), self.effect_value);
        assert_eq!(actual.state(), self.document);
        let state = actual.shared().borrow().clone();
        assert_eq!(state.saved_revision, self.state.saved_revision);
        assert_eq!(
            state.pending_save_revision,
            self.state.pending_save_revision
        );
        assert_eq!(
            state.latest_projection_revision,
            self.state.latest_projection_revision
        );
        assert_eq!(state.search, self.state.search);
        assert_eq!(state.search_visible, self.state.search_visible);
        assert_eq!(state.search_results, self.state.search_results);
        assert_eq!(state.active_match, self.state.active_match);
        compare_storage(&state, &self.state);
        compare_navigation(&state, &self.state)?;
        compare_history(&state, &self.state)
    }
}

fn compare_storage(actual: &State, expected: &State) {
    assert_eq!(actual.storage.text(), expected.storage.text());
    assert_eq!(
        actual.storage.has_pending_save(),
        expected.storage.has_pending_save()
    );
    assert_eq!(actual.storage.can_save(), expected.storage.can_save());
    assert_eq!(
        actual.storage.is_markdown_file(),
        expected.storage.is_markdown_file()
    );
    assert_eq!(
        actual.clipboard.has_pending_write(),
        expected.clipboard.has_pending_write()
    );
}

fn compare_navigation(actual: &State, expected: &State) -> TestResult {
    use crate::search_navigation::contract_tests::ScrollContract;
    ScrollContract::assert_retained_state(&expected.search_navigation, &actual.search_navigation);
    let mut actual = actual.search_navigation.clone();
    let mut expected = expected.search_navigation.clone();
    actual.activate(&(1..3))?;
    expected.activate(&(1..3))?;
    ScrollContract::assert_independent_intents(&actual, &expected)
}

fn compare_history(actual: &State, expected: &State) -> TestResult {
    let mut actual = actual.clone();
    let mut expected = expected.clone();
    assert_eq!(actual.history.undo_len(), expected.history.undo_len());
    assert_eq!(actual.history.redo_len(), expected.history.redo_len());
    while expected.history.undo_len() > 0 {
        actual.undo()?;
        expected.undo()?;
        compare_snapshot(&actual, &expected);
    }
    while expected.history.redo_len() > 0 {
        actual.redo()?;
        expected.redo()?;
        compare_snapshot(&actual, &expected);
    }
    Ok(())
}

fn compare_snapshot(actual: &State, expected: &State) {
    assert_eq!(actual.snapshot.text(), expected.snapshot.text());
    assert_eq!(actual.snapshot.selection(), expected.snapshot.selection());
    assert_eq!(actual.snapshot.revision(), expected.snapshot.revision());
    assert_eq!(
        actual.snapshot.is_read_only(),
        expected.snapshot.is_read_only()
    );
    assert_eq!(actual.history.undo_len(), expected.history.undo_len());
    assert_eq!(actual.history.redo_len(), expected.history.redo_len());
}
