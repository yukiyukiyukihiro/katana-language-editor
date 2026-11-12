use super::BatchOptions;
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
        Self::prepare_observed(
            current,
            batch,
            binding,
            session,
            BatchOptions::new(image_settings, None),
        )
    }

    pub(in crate::effects::transaction) fn prepare_observed(
        current: &State,
        batch: EventBatch,
        binding: Option<ScrollBinding>,
        session: SessionCandidate,
        options: BatchOptions,
    ) -> Result<Self, HostError> {
        Self::validate_observed_input(
            current,
            &batch,
            options.observation.as_ref(),
            options.global_operation.as_ref(),
        )?;
        Self::prepare_validated(current, batch, binding, session, options)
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
        mut session: SessionCandidate,
        options: BatchOptions,
    ) -> Result<Self, HostError> {
        let mut next = current.clone();
        session.install(&mut next);
        /* WHY: 外部I/Oに失敗した候補の配送記録を、実状態へ漏らさない。 */
        let journal_fork = next.search_navigation.fork_journal();
        let binding = binding.unwrap_or_else(|| next.search_navigation.current_binding());
        let recovery = next.search_navigation.plan_recovery(binding);
        Self::apply_document(&mut next, current, batch, options)?;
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
        options: BatchOptions,
    ) -> Result<(), HostError> {
        next.image_ingest.workspace_settings = options.image_settings;
        next.format_settings = options.format_settings;
        observed::apply(next, current, batch, options.observation)?;
        if let Some(operation) = options.global_operation {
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
        self.next.format_settings = None;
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
