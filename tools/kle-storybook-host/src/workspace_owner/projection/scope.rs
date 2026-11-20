use super::{WorkspaceAppOwner, WorkspaceBindingStamp, WorkspaceDialogPort};
use super::{
    WorkspaceEffectLog, WorkspaceEffectOutcome, WorkspaceProjectionError, WorkspaceRejection,
};
use crate::effects::ObservationMode;
use crate::event_batch::EventBatch;
use crate::search_navigation::delivery::DeliveryAttempt;
use katana_ui_core::egui::text_command_surface::{
    KucOpaqueHostEffectBatch, KucOpaqueHostEffectError,
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

#[derive(Clone)]
pub(crate) struct WorkspaceEffectScope {
    owner: Weak<RefCell<WorkspaceAppOwner>>,
    stamp: WorkspaceBindingStamp,
    projection: u64,
    result: WorkspaceEffectLog,
    dialog: Option<WorkspaceDialogPort>,
    pub(super) staging: Option<Rc<super::staging::Queue>>,
    sealed_staging: Option<Weak<super::staging::Queue>>,
    pub(super) activity: Option<Rc<Cell<bool>>>,
    notice_protection: Option<Rc<Cell<Option<u64>>>>,
}

mod classification;
mod context_capabilities;
mod dialog;
mod global;
mod notice;
mod observed;
mod owner;
mod recovery;
mod sealed_staging;

#[cfg(test)]
#[path = "scope_tests.rs"]
mod tests;

impl WorkspaceEffectScope {
    pub(super) fn new(
        owner: &Rc<RefCell<WorkspaceAppOwner>>,
        stamp: WorkspaceBindingStamp,
        projection: u64,
        result: WorkspaceEffectLog,
    ) -> Self {
        Self {
            owner: Rc::downgrade(owner),
            stamp,
            projection,
            result,
            dialog: None,
            staging: None,
            sealed_staging: None,
            activity: None,
            notice_protection: None,
        }
    }

    pub(crate) fn effect(&self, edit_revision: u64, batch: EventBatch) -> KucOpaqueHostEffectBatch {
        self.mark_activity();
        let scope = self.clone();
        KucOpaqueHostEffectBatch::from_handler(move || scope.consume(edit_revision, batch, None))
    }

    fn consume(
        &self,
        edit_revision: u64,
        batch: EventBatch,
        delivery: Option<DeliveryAttempt>,
    ) -> Result<(), KucOpaqueHostEffectError> {
        if let Some(queue) = &self.sealed_staging {
            if let Some(queue) = queue.upgrade() {
                return queue.enqueue(self.clone(), edit_revision, batch, delivery);
            }
            self.reject_closed(delivery);
            return Err(KucOpaqueHostEffectError);
        }
        if let Some(queue) = &self.staging {
            return queue.enqueue(self.clone(), edit_revision, batch, delivery);
        }
        self.consume_immediate(edit_revision, batch, delivery)
    }

    pub(super) fn consume_immediate(
        &self,
        edit_revision: u64,
        batch: EventBatch,
        delivery: Option<DeliveryAttempt>,
    ) -> Result<(), KucOpaqueHostEffectError> {
        let outcome = self.apply(edit_revision, batch);
        if !matches!(outcome, WorkspaceEffectOutcome::Applied)
            && let Some(delivery) = delivery
        {
            delivery.reject();
        }
        let fault = matches!(outcome, WorkspaceEffectOutcome::Fault(_));
        self.result.record(outcome);
        if fault {
            Err(KucOpaqueHostEffectError)
        } else {
            Ok(())
        }
    }

    pub(super) fn reject_closed(&self, delivery: Option<DeliveryAttempt>) {
        if let Some(delivery) = delivery {
            delivery.reject();
        }
        self.result.record(WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::StagedFrameClosed,
        ));
    }

    pub(super) fn record_outcome(&self, outcome: WorkspaceEffectOutcome) {
        self.result.record(outcome);
    }

    fn apply(&self, edit_revision: u64, batch: EventBatch) -> WorkspaceEffectOutcome {
        self.apply_with_observation(edit_revision, batch, ObservationMode::NoObservation)
    }

    fn apply_with_observation(
        &self,
        edit_revision: u64,
        batch: EventBatch,
        observation: ObservationMode,
    ) -> WorkspaceEffectOutcome {
        self.with_owner(|owner| self.apply_to_owner(owner, edit_revision, batch, observation))
    }

    fn apply_to_owner(
        &self,
        owner: &mut WorkspaceAppOwner,
        edit_revision: u64,
        batch: EventBatch,
        observation: ObservationMode,
    ) -> WorkspaceEffectOutcome {
        if let Some(outcome) = self.guard(owner) {
            return outcome;
        }
        let Some(host) = owner.coordinator.active_host().cloned() else {
            return WorkspaceEffectOutcome::Rejected(WorkspaceRejection::NonText);
        };
        /* WHY: guardと外部IOの間にactive交換を入れないため、apply完了までownerのRefを保持する。 */
        let options = Self::document_options(owner, observation);
        self.apply_current(
            &host,
            edit_revision,
            batch,
            options,
            &mut owner.document_search,
        )
    }

    fn should_clear_error(host: &crate::FunctionalEditorHost, batch: &EventBatch) -> Option<bool> {
        host.shared()
            .try_borrow()
            .ok()
            .map(|state| batch.clears_error(&state))
    }

    fn record_notice(
        notice: &mut Option<String>,
        outcome: &WorkspaceEffectOutcome,
        clear_error: bool,
    ) {
        match outcome {
            WorkspaceEffectOutcome::Applied if clear_error => *notice = None,
            WorkspaceEffectOutcome::OperationRejected(error) => *notice = Some(error.to_string()),
            _ => {}
        }
    }

    pub(super) fn guard(&self, owner: &WorkspaceAppOwner) -> Option<WorkspaceEffectOutcome> {
        let accepted = match owner.accepts_binding(&self.stamp) {
            Ok(accepted) => accepted,
            Err(error) => return Some(WorkspaceEffectOutcome::Fault(error.into())),
        };
        if owner.coordinator.active_host().is_none() {
            return Some(WorkspaceEffectOutcome::Rejected(
                WorkspaceRejection::NonText,
            ));
        }
        if !accepted {
            return Some(WorkspaceEffectOutcome::Rejected(
                WorkspaceRejection::BindingChanged,
            ));
        }
        if owner.projection.revision != self.projection {
            return Some(WorkspaceEffectOutcome::Rejected(
                WorkspaceRejection::OldProjection,
            ));
        }
        None
    }
}
