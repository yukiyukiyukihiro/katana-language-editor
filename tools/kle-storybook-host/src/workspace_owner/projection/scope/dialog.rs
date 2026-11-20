use super::{
    WorkspaceDialogPort, WorkspaceEffectOutcome, WorkspaceEffectScope, WorkspaceProjectionError,
    WorkspaceRejection,
};
use crate::{
    HostError,
    event_batch::EventBatch,
    search_navigation::delivery::{DeliveryAttempt, ProjectionDelivery},
};
use katana_ui_core::egui::text_command_surface::{
    KucOpaqueHostEffectBatch, KucOpaqueHostEffectError, SelectionDialogEvent,
};

#[cfg(test)]
mod tests;

impl WorkspaceEffectScope {
    pub(in crate::workspace_owner::projection) fn with_dialog(
        mut self,
        dialog: Option<WorkspaceDialogPort>,
    ) -> Self {
        self.dialog = dialog;
        self
    }

    pub(crate) fn effect_with_dialog(
        &self,
        edit_revision: u64,
        batch: EventBatch,
        events: Vec<SelectionDialogEvent>,
        delivery: Option<&ProjectionDelivery>,
    ) -> KucOpaqueHostEffectBatch {
        self.mark_activity();
        let scope = self.clone();
        let attempt = delivery.map(|delivery| delivery.capture(&batch.text));
        KucOpaqueHostEffectBatch::from_handler(move || {
            scope.consume_combined(edit_revision, batch, events, attempt)
        })
    }

    fn consume_combined(
        &self,
        edit_revision: u64,
        batch: EventBatch,
        events: Vec<SelectionDialogEvent>,
        attempt: Option<DeliveryAttempt>,
    ) -> Result<(), KucOpaqueHostEffectError> {
        if let Some(queue) = &self.sealed_staging {
            if let Some(queue) = queue.upgrade() {
                return queue.enqueue_combined(self.clone(), edit_revision, batch, events, attempt);
            }
            self.reject_closed(attempt);
            return Err(KucOpaqueHostEffectError);
        }
        if let Some(queue) = &self.staging {
            return queue.enqueue_combined(self.clone(), edit_revision, batch, events, attempt);
        }
        self.consume_combined_immediate(edit_revision, batch, events, attempt)
    }

    pub(in crate::workspace_owner::projection) fn consume_combined_immediate(
        &self,
        edit_revision: u64,
        batch: EventBatch,
        events: Vec<SelectionDialogEvent>,
        attempt: Option<DeliveryAttempt>,
    ) -> Result<(), KucOpaqueHostEffectError> {
        if let Err(outcome) = self.validate_dialog(&events) {
            if let Some(attempt) = attempt {
                attempt.reject();
            }
            return self.record_dialog_result(outcome);
        }
        if !batch.is_empty() && !self.consume_document(edit_revision, batch, attempt)? {
            return Ok(());
        }
        self.consume_dialog(&events)
    }

    fn consume_document(
        &self,
        edit_revision: u64,
        batch: EventBatch,
        attempt: Option<DeliveryAttempt>,
    ) -> Result<bool, KucOpaqueHostEffectError> {
        let outcome = self.apply(edit_revision, batch);
        let accepted = matches!(outcome, WorkspaceEffectOutcome::Applied);
        if !accepted && let Some(attempt) = attempt {
            attempt.reject();
        }
        self.record_dialog_result(outcome)?;
        Ok(accepted)
    }

    fn validate_dialog(
        &self,
        events: &[SelectionDialogEvent],
    ) -> Result<(), WorkspaceEffectOutcome> {
        let owner = self
            .owner
            .upgrade()
            .ok_or(WorkspaceEffectOutcome::Rejected(
                WorkspaceRejection::OwnerDropped,
            ))?;
        let owner = owner
            .try_borrow()
            .map_err(|_| WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::OwnerBorrow))?;
        self.guard_dialog(&owner)?;
        let dialog = self.dialog.as_ref().ok_or(WorkspaceEffectOutcome::Fault(
            WorkspaceProjectionError::Host(HostError::UnsupportedEvent),
        ))?;
        dialog
            .validate(events)
            .map_err(WorkspaceEffectOutcome::Fault)
    }

    fn consume_dialog(
        &self,
        events: &[SelectionDialogEvent],
    ) -> Result<(), KucOpaqueHostEffectError> {
        let outcome = self.apply_dialog(events);
        self.record_dialog_result(outcome)
    }

    fn apply_dialog(&self, events: &[SelectionDialogEvent]) -> WorkspaceEffectOutcome {
        let Some(owner) = self.owner.upgrade() else {
            return WorkspaceEffectOutcome::Rejected(WorkspaceRejection::OwnerDropped);
        };
        let mut owner = match owner.try_borrow_mut() {
            Ok(owner) => owner,
            Err(_) => return WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::OwnerBorrow),
        };
        if let Err(outcome) = self.guard_dialog(&owner) {
            return outcome;
        }
        let Some(dialog) = &self.dialog else {
            return WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::Host(
                HostError::UnsupportedEvent,
            ));
        };
        match dialog.apply(&mut owner, events) {
            Ok(()) => WorkspaceEffectOutcome::Applied,
            Err(error) => WorkspaceEffectOutcome::Fault(error),
        }
    }

    fn guard_dialog(&self, owner: &crate::WorkspaceAppOwner) -> Result<(), WorkspaceEffectOutcome> {
        if owner.projection.revision != self.projection {
            return Err(WorkspaceEffectOutcome::Rejected(
                WorkspaceRejection::OldProjection,
            ));
        }
        let current = owner
            .binding_stamp()
            .map_err(|error| WorkspaceEffectOutcome::Fault(error.into()))?;
        if !self.stamp.same_navigation_binding(&current) {
            return Err(WorkspaceEffectOutcome::Rejected(
                WorkspaceRejection::BindingChanged,
            ));
        }
        if !owner.coordinator.search_modal_open() {
            return Err(WorkspaceEffectOutcome::Rejected(
                WorkspaceRejection::DialogClosed,
            ));
        }
        Ok(())
    }

    fn record_dialog_result(
        &self,
        outcome: WorkspaceEffectOutcome,
    ) -> Result<(), KucOpaqueHostEffectError> {
        let fault = matches!(outcome, WorkspaceEffectOutcome::Fault(_));
        self.result.record(outcome);
        if fault {
            Err(KucOpaqueHostEffectError)
        } else {
            Ok(())
        }
    }
}
