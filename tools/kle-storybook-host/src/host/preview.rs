use super::{FunctionalEditorHost, HostError, State};
use std::{cell::RefCell, rc::Rc};

impl FunctionalEditorHost {
    pub(crate) fn isolated_history_preview(
        &self,
        candidate: &State,
        reserved_projection: u64,
    ) -> Result<Self, HostError> {
        let mut state = candidate.clone();
        let _journal = state.search_navigation.fork_journal();
        state.latest_projection_revision = reserved_projection;
        let notice = self
            .effect_error
            .try_borrow()
            .map_err(|_| HostError::StateBorrowConflict)?
            .clone();
        Ok(Self {
            document_identity: self.document_identity,
            state: Rc::new(RefCell::new(state)),
            effect_error: Rc::new(RefCell::new(notice)),
            standalone_history: crate::history_input::standalone::Registration::default(),
        })
    }
}
