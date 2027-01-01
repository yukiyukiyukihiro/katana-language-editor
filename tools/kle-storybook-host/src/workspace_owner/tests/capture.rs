use super::TestResult;
use crate::{DocumentState, FunctionalEditorHost, host::State};
use std::rc::Rc;

pub(super) struct HostCapture {
    host: FunctionalEditorHost,
    document: DocumentState,
    expected: State,
    effect: Option<String>,
}

impl HostCapture {
    pub fn new(host: &FunctionalEditorHost) -> Self {
        Self {
            host: host.clone(),
            document: host.state(),
            expected: host.shared().borrow().clone(),
            effect: host.last_effect_error(),
        }
    }

    pub fn unchanged(&self) -> TestResult {
        self.same_host(&self.host)?;
        let actual = self.host.shared().borrow().clone();
        assert_eq!(self.host.state(), self.document);
        assert_eq!(self.host.last_effect_error(), self.effect);
        assert_eq!(actual.saved_revision, self.expected.saved_revision);
        assert_eq!(
            actual.pending_save_revision,
            self.expected.pending_save_revision
        );
        assert_eq!(
            actual.latest_projection_revision,
            self.expected.latest_projection_revision
        );
        assert_eq!(actual.search, self.expected.search);
        assert_eq!(actual.search_visible, self.expected.search_visible);
        assert_eq!(actual.search_results, self.expected.search_results);
        assert_eq!(actual.active_match, self.expected.active_match);
        self.storage(&actual);
        self.navigation(&actual)?;
        self.history(&actual)
    }

    pub fn same_host(&self, actual: &FunctionalEditorHost) -> TestResult {
        assert!(Rc::ptr_eq(&actual.shared(), &self.host.shared()));
        assert!(Rc::ptr_eq(
            &actual.effect_error_slot(),
            &self.host.effect_error_slot()
        ));
        Ok(())
    }

    fn storage(&self, actual: &State) {
        assert_eq!(actual.storage.text(), self.expected.storage.text());
        assert_eq!(actual.storage.can_save(), self.expected.storage.can_save());
        assert_eq!(
            actual.storage.has_pending_save(),
            self.expected.storage.has_pending_save()
        );
        assert_eq!(
            actual.storage.is_markdown_file(),
            self.expected.storage.is_markdown_file()
        );
        assert_eq!(
            actual.clipboard.has_pending_write(),
            self.expected.clipboard.has_pending_write()
        );
    }

    fn navigation(&self, actual: &State) -> TestResult {
        use crate::search_navigation::contract_tests::ScrollContract;
        let mut actual = actual.search_navigation.clone();
        let mut expected = self.expected.search_navigation.clone();
        ScrollContract::assert_retained_state(&expected, &actual);
        actual.activate(&(0..1))?;
        expected.activate(&(0..1))?;
        ScrollContract::assert_independent_intents(&actual, &expected)
    }

    fn history(&self, actual: &State) -> TestResult {
        let mut actual = actual.clone();
        let mut expected = self.expected.clone();
        Self::snapshot(&actual, &expected);
        while expected.history.undo_len() > 0 {
            actual.undo()?;
            expected.undo()?;
            Self::snapshot(&actual, &expected);
        }
        while expected.history.redo_len() > 0 {
            actual.redo()?;
            expected.redo()?;
            Self::snapshot(&actual, &expected);
        }
        Ok(())
    }

    fn snapshot(actual: &State, expected: &State) {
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
}
