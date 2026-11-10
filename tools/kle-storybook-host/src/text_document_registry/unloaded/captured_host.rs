use super::{FunctionalEditorHost, Rc, TestResult};
use crate::{DocumentState, host::State};

pub(super) struct Loaded {
    pub(super) host: FunctionalEditorHost,
    document: DocumentState,
    state: State,
    effect: Option<String>,
}

impl Loaded {
    pub(super) fn new(host: &FunctionalEditorHost) -> Self {
        Self {
            host: host.clone(),
            document: host.state(),
            state: host.shared().borrow().clone(),
            effect: host.last_effect_error(),
        }
    }

    pub(super) fn unchanged(&self, host: &FunctionalEditorHost) -> TestResult {
        assert!(Rc::ptr_eq(&host.shared(), &self.host.shared()));
        assert!(Rc::ptr_eq(
            &host.effect_error_slot(),
            &self.host.effect_error_slot()
        ));
        assert_eq!(host.last_effect_error(), self.effect);
        assert_eq!(host.state(), self.document);
        let shared = host.shared();
        let state = shared.borrow();
        assert_eq!(state.saved_revision, self.state.saved_revision);
        assert_eq!(
            state.pending_save_revision,
            self.state.pending_save_revision
        );
        assert_eq!(
            state.latest_projection_revision,
            self.state.latest_projection_revision
        );
        self.search(&state)?;
        self.storage(&state);
        Ok(())
    }

    fn search(&self, state: &State) -> TestResult {
        assert_eq!(state.search, self.state.search);
        assert_eq!(state.search_visible, self.state.search_visible);
        assert_eq!(state.search_results, self.state.search_results);
        assert_eq!(state.active_match, self.state.active_match);
        assert_eq!(
            state.search_navigation.pending(),
            self.state.search_navigation.pending()
        );
        crate::search_navigation::contract_tests::ScrollContract::assert_retained_state(
            &self.state.search_navigation,
            &state.search_navigation,
        );
        Ok(())
    }

    fn storage(&self, state: &State) {
        assert_eq!(state.storage.text(), self.state.storage.text());
        assert_eq!(state.storage.can_save(), self.state.storage.can_save());
        assert_eq!(
            state.storage.has_pending_save(),
            self.state.storage.has_pending_save()
        );
        assert_eq!(
            state.storage.is_markdown_file(),
            self.state.storage.is_markdown_file()
        );
        assert_eq!(
            state.clipboard.has_pending_write(),
            self.state.clipboard.has_pending_write()
        );
    }
}
