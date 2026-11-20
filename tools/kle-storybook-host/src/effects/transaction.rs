use super::HostEffectApplier;
use crate::search_navigation::ScrollBinding;
use crate::{
    event_batch::EventBatch,
    host::{HostError, State},
    search_events::SearchEventHandler,
};
use std::{cell::RefCell, rc::Rc};

pub(crate) mod options;
mod prepared;
mod workspace;
use options::{BatchOptions, ObservationMode};
use prepared::PreparedBatch;
use workspace::{SessionCandidate, SessionOwner};

impl HostEffectApplier {
    pub(crate) fn apply_observed_standalone_batch(
        state: &Rc<RefCell<State>>,
        expected: u64,
        projection: u64,
        batch: EventBatch,
        observation: crate::HistoryObservation,
    ) -> Result<(), HostError> {
        Self::apply_common_batch(
            state,
            expected,
            projection,
            batch,
            None,
            BatchOptions::for_ui_root(None, ObservationMode::complete_pair(observation)),
            SessionOwner::Standalone,
        )
    }

    pub(crate) fn apply_ui_root_batch(
        state: &Rc<RefCell<State>>,
        expected: u64,
        projection: u64,
        batch: EventBatch,
    ) -> Result<(), HostError> {
        Self::apply_common_batch(
            state,
            expected,
            projection,
            batch,
            None,
            BatchOptions::for_ui_root(None, ObservationMode::NoObservation),
            SessionOwner::Standalone,
        )
    }

    pub(crate) fn apply_history_edit(
        candidate: &mut State,
        live: &State,
        mut batch: EventBatch,
        observation: crate::HistoryObservation,
    ) -> Result<(), HostError> {
        let index = batch
            .terminal_undo_index()
            .ok_or(HostError::MixedEditAndHistory)?;
        batch.text.remove(index);
        /* WHY: KUC の確定 after は、保留された Undo の直前に表示された本文に対応する。 */
        prepared::observed::apply(
            candidate,
            live,
            batch,
            ObservationMode::complete_pair(observation),
        )
    }

    #[cfg(test)]
    pub(crate) fn apply_bound_batch(
        state: &Rc<RefCell<State>>,
        expected: u64,
        expected_projection: u64,
        batch: EventBatch,
        binding: Option<ScrollBinding>,
    ) -> Result<(), HostError> {
        Self::apply_bound_batch_with_image_settings(
            state,
            expected,
            expected_projection,
            batch,
            binding,
            None,
        )
    }

    #[cfg(test)]
    pub(crate) fn apply_bound_batch_with_image_settings(
        state: &Rc<RefCell<State>>,
        expected: u64,
        expected_projection: u64,
        batch: EventBatch,
        binding: Option<ScrollBinding>,
        image_settings: Option<serde_json::Value>,
    ) -> Result<(), HostError> {
        Self::apply_common_batch(
            state,
            expected,
            expected_projection,
            batch,
            binding,
            BatchOptions::new(image_settings, None),
            SessionOwner::Standalone,
        )
    }

    fn apply_common_batch(
        state: &Rc<RefCell<State>>,
        expected: u64,
        expected_projection: u64,
        batch: EventBatch,
        binding: Option<ScrollBinding>,
        options: BatchOptions,
        session: SessionOwner<'_>,
    ) -> Result<(), HostError> {
        let mut current = state
            .try_borrow_mut()
            .map_err(|_| HostError::StateBorrowConflict)?;
        Self::check_batch_source(&current, expected, expected_projection)?;
        let candidate = session.candidate();
        PreparedBatch::prepare_observed(&current, batch, binding, candidate, options)
            .and_then(|prepared| prepared.commit(&mut current, session))
    }

    fn check_batch_source(
        state: &State,
        expected: u64,
        expected_projection: u64,
    ) -> Result<(), HostError> {
        Self::check_revision(state, expected)?;
        Self::check_projection(state, expected_projection)?;
        state.check_history_restore()
    }

    fn prepare_journal(
        state: &mut State,
        fork: crate::search_navigation::delivery::JournalFork,
    ) -> Result<crate::search_navigation::delivery::PreparedJournalCommit, HostError> {
        state
            .search_navigation
            .prepare_journal_commit(fork)
            .map_err(|_| HostError::NavigationJournalMismatch)
    }

    fn commit_batch(
        current: &mut State,
        next: State,
        prepared_journal: crate::search_navigation::delivery::PreparedJournalCommit,
        session: workspace::PreparedSessionCommit<'_>,
        recovery: Vec<std::rc::Rc<crate::search_navigation::delivery::Receipt>>,
    ) {
        *current = next;
        prepared_journal.commit();
        session.commit();
        current.search_navigation.commit_recovery(recovery);
    }

    fn apply_events(next: &mut State, current: &State, batch: EventBatch) -> Result<(), HostError> {
        let input_document = next
            .history_input_document
            .as_ref()
            .map(|document| document.observe(&batch.text))
            .transpose()?;
        let requests_document_write = batch.toolbar.iter().any(|event| matches!(event,
            katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent::CommandActivated { action_id }
            if matches!(action_id.as_str(), "save" | "format")));
        Self::apply_texts(next, batch.text)?;
        SearchEventHandler::apply_events(next, &batch.search)?;
        Self::apply_toolbar(next, batch.toolbar)?;
        if requests_document_write && next.image_ingest.has_pending() {
            return Err(HostError::MixedExternalWrites);
        }
        next.validate_image_batch(current)?;
        next.history_input_document = input_document;
        Ok(())
    }

    pub(crate) fn prepare_projection(
        state: &Rc<RefCell<State>>,
        projection: u64,
        binding: ScrollBinding,
    ) -> Result<(), HostError> {
        let mut current = state
            .try_borrow_mut()
            .map_err(|_| HostError::StateBorrowConflict)?;
        Self::check_projection(&current, projection)?;
        let mut next = current.clone();
        let recovery = next.search_navigation.plan_recovery(binding);
        *current = next;
        current.search_navigation.commit_recovery(recovery);
        Ok(())
    }
}
