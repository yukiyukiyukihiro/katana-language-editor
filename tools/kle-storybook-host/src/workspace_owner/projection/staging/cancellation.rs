use super::{DeliveryAttempt, KucOpaqueHostEffectError, PendingInput, WorkspaceEffectScope};
use std::cell::Cell;

pub(super) struct Cancellation {
    active: Cell<bool>,
    pub(super) scope: WorkspaceEffectScope,
    delivery: Cell<Option<DeliveryAttempt>>,
}

impl Cancellation {
    pub(super) fn claim_history(&self) -> Result<Option<DeliveryAttempt>, ()> {
        if !self.active.replace(false) {
            return Err(());
        }
        Ok(self.delivery.take())
    }

    pub(super) fn consume_observed(
        &self,
        revision: u64,
        input: PendingInput,
        observation: crate::HistoryObservation,
    ) -> Result<(), super::ObservedDocumentEffectError> {
        if !self.active.replace(false) {
            return Err(super::ObservedDocumentEffectError::Closed);
        }
        let delivery = self.delivery.take();
        match input {
            PendingInput::Document(batch) => {
                self.scope
                    .consume_observed(revision, batch, delivery, observation)
            }
            PendingInput::Combined(_, _) => {
                self.scope.reject_closed(delivery);
                Err(super::ObservedDocumentEffectError::CombinedEffect)
            }
        }
    }

    pub(super) fn consume_notification_idle(
        &self,
        revision: u64,
        input: PendingInput,
        observation: crate::HistoryObservation,
    ) -> Result<(), super::ObservedDocumentEffectError> {
        if !self.active.replace(false) {
            return Err(super::ObservedDocumentEffectError::Closed);
        }
        let delivery = self.delivery.take();
        match input {
            PendingInput::Document(batch) => {
                self.scope
                    .consume_notification_idle(revision, batch, delivery, observation)
            }
            PendingInput::Combined(_, _) => {
                self.scope.reject_closed(delivery);
                Err(super::ObservedDocumentEffectError::CombinedEffect)
            }
        }
    }
    pub(super) fn new(scope: WorkspaceEffectScope, delivery: Option<DeliveryAttempt>) -> Self {
        Self {
            active: Cell::new(true),
            scope,
            delivery: Cell::new(delivery),
        }
    }

    pub(super) fn reject(&self) {
        if self.active.replace(false) {
            self.scope.reject_closed(self.delivery.take());
        }
    }

    pub(super) fn consume(
        &self,
        revision: u64,
        input: PendingInput,
    ) -> Result<(), KucOpaqueHostEffectError> {
        if !self.active.replace(false) {
            return Ok(());
        }
        let delivery = self.delivery.take();
        match input {
            PendingInput::Document(batch) => {
                self.scope.consume_immediate(revision, batch, delivery)
            }
            PendingInput::Combined(batch, events) => self
                .scope
                .consume_combined_immediate(revision, batch, events, delivery),
        }
    }
}
