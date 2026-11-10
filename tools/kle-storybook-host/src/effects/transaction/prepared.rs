use super::{HostEffectApplier, HostError, SessionCandidate, SessionOwner, State};
use crate::{event_batch::EventBatch, search_navigation::ScrollBinding};
use std::rc::Rc;
mod observed;

pub(in crate::effects::transaction) struct PreparedBatch {
    next: State,
    prepared_journal: crate::search_navigation::delivery::PreparedJournalCommit,
    session: SessionCandidate,
    recovery: Vec<Rc<crate::search_navigation::delivery::Receipt>>,
}

impl PreparedBatch {
    #[cfg(test)]
    pub(in crate::effects::transaction) fn prepare(
        current: &State,
        batch: EventBatch,
        binding: Option<ScrollBinding>,
        image_settings: Option<serde_json::Value>,
        session: SessionCandidate,
    ) -> Result<Self, HostError> {
        Self::prepare_observed(current, batch, binding, image_settings, session, None, None)
    }

    pub(in crate::effects::transaction) fn prepare_observed(
        current: &State,
        batch: EventBatch,
        binding: Option<ScrollBinding>,
        image_settings: Option<serde_json::Value>,
        session: SessionCandidate,
        observation: Option<crate::HistoryObservation>,
        global_operation: Option<crate::global_operation::GlobalOperationRequest>,
    ) -> Result<Self, HostError> {
        Self::validate_observed_input(
            current,
            &batch,
            observation.as_ref(),
            global_operation.as_ref(),
        )?;
        Self::prepare_validated(
            current,
            batch,
            binding,
            image_settings,
            session,
            observation,
            global_operation,
        )
    }

    fn validate_observed_input(
        current: &State,
        batch: &EventBatch,
        observation: Option<&crate::HistoryObservation>,
        global_operation: Option<&crate::global_operation::GlobalOperationRequest>,
    ) -> Result<(), HostError> {
        if global_operation.is_some() && (!batch.is_empty() || observation.is_some()) {
            return Err(HostError::UnsupportedEvent);
        }
        if matches!(
            &current.history,
            crate::host_history::HistoryOwner::Observed(_)
        ) && batch.has_edit_and_history()
        {
            return Err(HostError::MixedEditAndHistory);
        }
        Ok(())
    }

    fn prepare_validated(
        current: &State,
        batch: EventBatch,
        binding: Option<ScrollBinding>,
        image_settings: Option<serde_json::Value>,
        mut session: SessionCandidate,
        observation: Option<crate::HistoryObservation>,
        global_operation: Option<crate::global_operation::GlobalOperationRequest>,
    ) -> Result<Self, HostError> {
        let mut next = current.clone();
        session.install(&mut next);
        next.image_ingest.workspace_settings = image_settings;
        /* WHY: 外部I/Oに失敗した候補の配送記録を、実状態へ漏らさない。 */
        let journal_fork = next.search_navigation.fork_journal();
        let binding = binding.unwrap_or_else(|| next.search_navigation.current_binding());
        let recovery = next.search_navigation.plan_recovery(binding);
        Self::apply_document(&mut next, current, batch, observation, global_operation)?;
        next.check_history_restore()?;
        let prepared_journal = HostEffectApplier::prepare_journal(&mut next, journal_fork)?;
        session.capture(&next);
        Ok(Self {
            next,
            prepared_journal,
            session,
            recovery,
        })
    }

    fn apply_document(
        next: &mut State,
        current: &State,
        batch: EventBatch,
        observation: Option<crate::HistoryObservation>,
        global_operation: Option<crate::global_operation::GlobalOperationRequest>,
    ) -> Result<(), HostError> {
        observed::apply(next, current, batch, observation)?;
        if let Some(operation) = global_operation {
            operation.apply(next)?;
        }
        Ok(())
    }

    pub(in crate::effects::transaction) fn commit(
        mut self,
        current: &mut State,
        owner: SessionOwner<'_>,
    ) -> Result<(), HostError> {
        let session = owner.prepare_commit(self.session)?;
        self.next.flush_external_io()?;
        self.next.image_ingest.workspace_settings = None;
        HostEffectApplier::commit_batch(
            current,
            self.next,
            self.prepared_journal,
            session,
            self.recovery,
        );
        Ok(())
    }
}

#[cfg(test)]
#[path = "prepared_tests.rs"]
mod tests;
