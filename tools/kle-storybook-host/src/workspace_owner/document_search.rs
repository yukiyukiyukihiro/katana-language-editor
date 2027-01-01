use super::{WorkspaceAppOwner, WorkspaceBindingStamp, projection::WorkspaceProjectionError};
use crate::{host::State, search::SearchState};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct DocumentSearchSession {
    query: String,
    replacement: String,
    case_sensitive: bool,
    whole_word: bool,
    regex: bool,
    visible: bool,
}

impl DocumentSearchSession {
    pub(crate) fn install(&self, state: &mut State) {
        let search = state.search.get_or_insert_with(SearchState::default);
        let changed = search.query != self.query
            || search.case_sensitive != self.case_sensitive
            || search.whole_word != self.whole_word
            || search.regex != self.regex;
        search.query.clone_from(&self.query);
        search.replacement.clone_from(&self.replacement);
        search.case_sensitive = self.case_sensitive;
        search.whole_word = self.whole_word;
        search.regex = self.regex;
        if changed {
            search.validation_error = None;
            state.search_results = None;
            state.active_match = None;
            state.search_navigation.clear();
        }
        state.search_visible = self.visible;
    }

    pub(crate) fn capture(&mut self, state: &State) {
        if let Some(search) = &state.search {
            self.query.clone_from(&search.query);
            self.replacement.clone_from(&search.replacement);
            self.case_sensitive = search.case_sensitive;
            self.whole_word = search.whole_word;
            self.regex = search.regex;
        }
        self.visible = state.search_visible;
    }
}

impl WorkspaceAppOwner {
    pub(super) fn prepare_document_search(
        &mut self,
        stamp: &WorkspaceBindingStamp,
    ) -> Result<(), WorkspaceProjectionError> {
        if self
            .search_binding
            .as_ref()
            .is_some_and(|old| old.same_navigation_binding(stamp))
        {
            return Ok(());
        }
        if let Some(host) = self.coordinator.active_host() {
            let shared = host.shared();
            let mut current = shared
                .try_borrow_mut()
                .map_err(|_| WorkspaceProjectionError::HostBorrow)?;
            let mut next = current.clone();
            self.document_search.install(&mut next);
            if next.search_visible {
                next.refresh_search()
                    .map_err(WorkspaceProjectionError::Host)?;
            }
            *current = next;
        }
        self.search_binding = Some(stamp.clone());
        Ok(())
    }
}
