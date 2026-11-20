use super::super::PendingInput;
use super::{
    BoundObservedRuntime, ForwardedInput, ForwardedObservedKucFrame, PendingDocumentEffect,
    WorkspaceLeaseProvider,
};
use crate::{CompleteRuntimeError, HistoryObservation};
use crate::{
    HistoryRestoreExecutionError, HostError, WorkspaceEffectOutcome, WorkspaceProjectionError,
    history_input::HistoryRestoreInput,
};
use katana_language_editor_egui::KucRootBindingReceipt;

impl PendingDocumentEffect {
    pub(super) fn restore_bound(
        mut self,
        observation: HistoryObservation,
        provider: &WorkspaceLeaseProvider,
        port: &mut ForwardedInput<'_, WorkspaceLeaseProvider>,
    ) -> Result<(), CompleteRuntimeError> {
        observation
            .snapshots()
            .map_err(|_| CompleteRuntimeError::InvalidObservation)?;
        let binding = observation.binding;
        let Some(PendingInput::Document(batch)) = self.input.take() else {
            return Err(CompleteRuntimeError::Effect);
        };
        let input = restore_input(batch, observation);
        let delivery = self
            .cancellation
            .claim_history()
            .map_err(|_| CompleteRuntimeError::Closed)?;
        let scope = &self.cancellation.scope;
        let result = restore_with_owner(provider, binding, input, port, scope);
        result.map_err(|error| {
            if let Some(delivery) = delivery {
                delivery.reject();
            }
            record_rejection(scope, error)
        })
    }
}

fn restore_with_owner(
    provider: &WorkspaceLeaseProvider,
    binding: crate::HistoryBinding,
    input: HistoryRestoreInput,
    port: &mut ForwardedInput<'_, WorkspaceLeaseProvider>,
    scope: &super::super::WorkspaceEffectScope,
) -> Result<(), HistoryRestoreExecutionError> {
    let mut owner = provider
        .owner
        .try_borrow_mut()
        .map_err(|_| WorkspaceProjectionError::OwnerBorrow)?;
    provider.restore_bound_history(&mut owner, binding, input, port, scope)
}

fn restore_input(
    batch: crate::event_batch::EventBatch,
    observation: HistoryObservation,
) -> HistoryRestoreInput {
    if let Some(operation) = batch.isolated_history_operation() {
        HistoryRestoreInput::bound_isolated(operation, observation)
    } else {
        HistoryRestoreInput::terminal(batch, observation)
    }
}

fn record_rejection(
    scope: &super::super::WorkspaceEffectScope,
    error: HistoryRestoreExecutionError,
) -> CompleteRuntimeError {
    if let HistoryRestoreExecutionError::Host(error @ HostError::UnobservedTerminalHistory) = error
    {
        let message = error.to_string();
        scope.record_outcome(WorkspaceEffectOutcome::OperationRejected(error));
        return crate::ObservedIsolatedHistoryError::OperationRejected(message).into();
    }
    scope.record_outcome(WorkspaceEffectOutcome::Fault(
        WorkspaceProjectionError::HistoryRestore(error.to_string()),
    ));
    CompleteRuntimeError::BoundRestore(error)
}

impl BoundObservedRuntime<'_> {
    pub fn receipt(&self) -> &KucRootBindingReceipt {
        self.port.receipt()
    }

    pub fn complete(mut self) -> Result<ForwardedObservedKucFrame, CompleteRuntimeError> {
        self.source
            .validate()
            .map_err(CompleteRuntimeError::Projection)?;
        if !self.port.receipt().consumed_once() {
            return Err(CompleteRuntimeError::InvalidObservation);
        }
        if let Some(effect) = self.effect.take() {
            self.complete_effect(effect)?;
        } else {
            self.complete_idle()?;
        }
        Ok(self.port.finish())
    }

    fn complete_idle(&self) -> Result<(), CompleteRuntimeError> {
        let Some((binding, _)) = self.source.active else {
            return Ok(());
        };
        let observation = self.observation(binding);
        if !observation.has_idle_snapshot() {
            return Ok(());
        }
        let owner =
            self.source.provider.owner.try_borrow().map_err(|_| {
                CompleteRuntimeError::Projection(WorkspaceProjectionError::OwnerBorrow)
            })?;
        let host = owner
            .coordinator
            .active_host()
            .ok_or(CompleteRuntimeError::Effect)?;
        let source = host.shared();
        let mut state = source
            .try_borrow_mut()
            .map_err(|_| CompleteRuntimeError::Projection(WorkspaceProjectionError::HostBorrow))?;
        if state.snapshot.is_read_only() {
            return Ok(());
        }
        crate::history_input::HistoryObservationFeeder::idle(&mut state, observation)
            .map_err(|error| CompleteRuntimeError::Projection(error.into()))
    }

    fn complete_effect(
        &mut self,
        effect: PendingDocumentEffect,
    ) -> Result<(), CompleteRuntimeError> {
        let Some((binding, _)) = self.source.active else {
            return effect.consume().map_err(|_| CompleteRuntimeError::Effect);
        };
        let observation = self.observation(binding);
        let provider = &self.source.provider;
        if effect.is_terminal_undo()
            || (effect.isolated_history_operation().is_some()
                && provider
                    .has_observed_history()
                    .map_err(CompleteRuntimeError::Projection)?)
        {
            return effect.restore_bound(observation, provider, &mut self.port);
        }
        Self::complete_document_observation(effect, observation)
    }

    fn complete_document_observation(
        effect: PendingDocumentEffect,
        observation: HistoryObservation,
    ) -> Result<(), CompleteRuntimeError> {
        if effect.is_single_document_text_edit() && observation.snapshots().is_ok() {
            return effect
                .consume_observed(observation)
                .map_err(|_| CompleteRuntimeError::Effect);
        }
        if effect.is_selection_only_document_effect() && observation.snapshots().is_ok() {
            return effect
                .consume_observed(observation)
                .map_err(|_| CompleteRuntimeError::Effect);
        }
        if effect.is_notification_only_document_effect() {
            return effect
                .consume_notification_idle(observation)
                .map_err(|_| CompleteRuntimeError::Effect);
        }
        effect.consume().map_err(|_| CompleteRuntimeError::Effect)
    }

    fn observation(&self, binding: crate::HistoryBinding) -> HistoryObservation {
        HistoryObservation::new(
            self.port.time(),
            binding,
            self.port.before().clone(),
            self.port.after().clone(),
        )
    }
}
