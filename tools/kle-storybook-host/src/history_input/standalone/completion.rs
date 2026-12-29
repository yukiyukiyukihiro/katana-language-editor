use super::{
    StandaloneHistoryError,
    queue::{Disposition, Queue},
    restore, validate_source,
};
use crate::{
    FunctionalEditorHost, HistoryBinding, HistoryInputDocument, HistoryObservation, HostError,
    LeaseProvider, event_batch::EventBatch, history_input::HistoryRestoreInput,
    host_history::HistoryOwner,
};
mod normal;
use katana_language_editor_egui::{
    ForwardedInput, ForwardedObservedKucFrame, KucRootBindingReceipt,
};

/// 呼び出し側は配送証跡の検査と固定の確定だけを行える。
///
/// ```compile_fail
/// use kle_storybook_host::ForwardedStandaloneInput;
/// fn bypass(input: ForwardedStandaloneInput<'_>) { let _ = input.complete(|_| Ok(())); }
/// ```
pub struct ForwardedStandaloneInput<'r> {
    ordered: std::rc::Rc<super::OrderedStage>,
    host: FunctionalEditorHost,
    binding: HistoryBinding,
    revision: u64,
    projection: u64,
    port: ForwardedInput<'r, LeaseProvider>,
    pending: Disposition,
    _queue: std::rc::Rc<Queue>,
}

impl<'r> ForwardedStandaloneInput<'r> {
    pub(super) fn new(
        host: FunctionalEditorHost,
        binding: HistoryBinding,
        revisions: (u64, u64),
        port: ForwardedInput<'r, LeaseProvider>,
        pending: Disposition,
        queue: std::rc::Rc<Queue>,
        ordered: std::rc::Rc<super::OrderedStage>,
    ) -> Self {
        Self {
            host,
            binding,
            revision: revisions.0,
            projection: revisions.1,
            ordered,
            port,
            pending,
            _queue: queue,
        }
    }

    pub fn receipt(&self) -> &KucRootBindingReceipt {
        self.port.receipt()
    }

    pub fn complete(
        mut self,
    ) -> Result<(HistoryInputDocument, ForwardedObservedKucFrame), StandaloneHistoryError> {
        validate_source(&self.host, self.revision, self.projection)?;
        if !self.receipt().consumed_once() {
            return Err(HostError::InvalidHistoryObservation.into());
        }
        let batch = match &mut self.pending {
            Disposition::Idle => EventBatch::empty(),
            Disposition::Effect(pending) => pending
                .batch
                .take()
                .ok_or(HostError::InvalidHistoryObservation)?,
        };
        let raw = self.apply(batch)?;
        Ok((raw, self.port.finish()))
    }

    fn apply(&mut self, batch: EventBatch) -> Result<HistoryInputDocument, StandaloneHistoryError> {
        let source = self.host.shared();
        let state = source
            .try_borrow()
            .map_err(|_| HostError::StateBorrowConflict)?;
        let direct = matches!(state.history, HistoryOwner::Direct(_));
        if direct && batch.has_edit_and_history() {
            return Err(HostError::UnobservedTerminalHistory.into());
        }
        let raw = HistoryInputDocument::presented(state.snapshot.clone()).observe(&batch.text)?;
        let writable = !state.snapshot.is_read_only();
        let clears_error = batch.clears_error(&state);
        drop(state);
        if let Some(plan) = self.ordered.take()? {
            let candidate = plan.finish(batch, self.observation())?;
            self.restore(HistoryRestoreInput::Ordered(Box::new(candidate)), true)?;
        } else {
            self.complete_batch(batch, direct, writable, clears_error)?;
        }
        Ok(raw)
    }

    fn complete_batch(
        &mut self,
        batch: EventBatch,
        direct: bool,
        writable: bool,
        clears_error: bool,
    ) -> Result<(), StandaloneHistoryError> {
        let observation = self.observation();
        let Some((batch, observation)) =
            self.restore_special(batch, observation, direct, clears_error)?
        else {
            return Ok(());
        };
        let permitted = writable && batch.permits_history_observation();
        if batch.is_empty() {
            return if permitted && observation.has_idle_snapshot() {
                self.observe_idle(observation)
            } else {
                Ok(())
            };
        }
        let observe = permitted && observation.snapshots().is_ok();
        self.apply_normal(batch, observe.then_some(observation), clears_error)
    }

    fn observation(&self) -> HistoryObservation {
        HistoryObservation::new(
            self.port.time(),
            self.binding,
            self.port.before().clone(),
            self.port.after().clone(),
        )
    }

    fn restore_special(
        &mut self,
        batch: EventBatch,
        observation: HistoryObservation,
        direct: bool,
        clears_error: bool,
    ) -> Result<Option<(EventBatch, HistoryObservation)>, StandaloneHistoryError> {
        if batch.terminal_undo_index().is_some() {
            self.restore(
                HistoryRestoreInput::terminal(batch, observation),
                clears_error,
            )?;
            return Ok(None);
        }
        if let Some(operation) = batch.isolated_history_operation().filter(|_| !direct) {
            observation.isolated_before()?;
            self.restore(
                HistoryRestoreInput::bound_isolated(operation, observation),
                clears_error,
            )?;
            return Ok(None);
        }
        Ok(Some((batch, observation)))
    }

    fn observe_idle(&self, observation: HistoryObservation) -> Result<(), StandaloneHistoryError> {
        let source = self.host.shared();
        let mut state = source
            .try_borrow_mut()
            .map_err(|_| HostError::StateBorrowConflict)?;
        crate::history_input::HistoryObservationFeeder::idle(&mut state, observation)?;
        Ok(())
    }

    fn restore(
        &mut self,
        input: HistoryRestoreInput,
        clears_error: bool,
    ) -> Result<(), StandaloneHistoryError> {
        let source = self.host.shared();
        let mut state = source
            .try_borrow_mut()
            .map_err(|_| HostError::StateBorrowConflict)?;
        restore::execute(
            &self.host,
            &mut state,
            input,
            &mut self.port,
            &mut self.pending,
            clears_error,
        )?;
        Ok(())
    }
}
