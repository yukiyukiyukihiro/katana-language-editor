use super::super::{PendingInput, WorkspaceEffectScope};
use super::{ForwardedInput, PendingDocumentEffect, WorkspaceLeaseProvider};
use crate::{
    CompleteRuntimeError, HistoryBinding, HistoryObservation, HistoryRestoreExecutionError,
    HostError, WorkspaceEffectOutcome, WorkspaceProjectionError, event_batch::EventBatch,
    history_input::HistoryRestoreInput,
};

impl PendingDocumentEffect {
    pub(super) fn restore_bound(
        mut self,
        observation: HistoryObservation,
        provider: &WorkspaceLeaseProvider,
        port: &mut ForwardedInput<'_, WorkspaceLeaseProvider>,
    ) -> Result<(), CompleteRuntimeError> {
        let Some(PendingInput::Document(batch)) = self.input.take() else {
            return Err(CompleteRuntimeError::Effect);
        };
        let binding = observation.binding;
        let input = restore_input(batch, observation)?;
        let delivery = self
            .cancellation
            .claim_history()
            .map_err(|_| CompleteRuntimeError::Closed)?;
        let scope = &self.cancellation.scope;
        restore_with_owner(provider, binding, input, port, scope).map_err(|error| {
            if let Some(delivery) = delivery {
                delivery.reject();
            }
            record_rejection(scope, error)
        })
    }
}

pub(super) fn restore_with_owner(
    provider: &WorkspaceLeaseProvider,
    binding: HistoryBinding,
    input: HistoryRestoreInput,
    port: &mut ForwardedInput<'_, WorkspaceLeaseProvider>,
    scope: &WorkspaceEffectScope,
) -> Result<(), HistoryRestoreExecutionError> {
    let mut owner = provider
        .owner
        .try_borrow_mut()
        .map_err(|_| WorkspaceProjectionError::OwnerBorrow)?;
    provider.restore_bound_history(&mut owner, binding, input, port, scope)
}

fn restore_input(
    batch: EventBatch,
    observation: HistoryObservation,
) -> Result<HistoryRestoreInput, CompleteRuntimeError> {
    let invalid =
        |_| CompleteRuntimeError::InvalidSelectionObservation(observation.observation_identity());
    if let Some(operation) = batch.isolated_history_operation() {
        observation.isolated_before().map_err(invalid)?;
        Ok(HistoryRestoreInput::bound_isolated(operation, observation))
    } else {
        observation.snapshots().map_err(invalid)?;
        Ok(HistoryRestoreInput::terminal(batch, observation))
    }
}

pub(super) fn record_rejection(
    scope: &WorkspaceEffectScope,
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
