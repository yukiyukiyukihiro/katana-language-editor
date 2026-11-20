use super::{
    ObservedDocumentEffectError, WorkspaceEffectOutcome, WorkspaceEffectScope,
    WorkspaceProjectionError,
};
use crate::search_navigation::delivery::DeliveryAttempt;

impl WorkspaceEffectScope {
    pub(super) fn finish_observed_delivery(
        &self,
        outcome: WorkspaceEffectOutcome,
        delivery: Option<DeliveryAttempt>,
    ) -> Result<(), ObservedDocumentEffectError> {
        let result = Self::observed_result(&outcome);
        if result.is_err()
            && let Some(delivery) = delivery
        {
            delivery.reject();
        }
        self.result.record(outcome);
        result
    }

    fn observed_result(
        outcome: &WorkspaceEffectOutcome,
    ) -> Result<(), ObservedDocumentEffectError> {
        match outcome {
            WorkspaceEffectOutcome::Applied => Ok(()),
            WorkspaceEffectOutcome::Rejected(reason) => {
                Err(ObservedDocumentEffectError::Rejected(*reason))
            }
            WorkspaceEffectOutcome::OperationRejected(_) => {
                Err(ObservedDocumentEffectError::OperationRejected)
            }
            WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::Host(
                crate::HostError::InvalidHistoryObservation,
            )) => Err(ObservedDocumentEffectError::InvalidObservation),
            WorkspaceEffectOutcome::Fault(_) => Err(ObservedDocumentEffectError::Fault),
        }
    }
}
