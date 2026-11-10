use super::{WorkspaceEffectScope, WorkspaceProjectionError};
use crate::{event_batch::EventBatch, search_navigation::delivery::DeliveryAttempt};
use katana_ui_core::egui::text_command_surface::KucOpaqueHostEffectError;
use katana_ui_core::egui::text_command_surface::SelectionDialogEvent;
use std::{
    cell::Cell,
    rc::{Rc, Weak},
};

mod cancellation;
mod observed;
mod observed_show;
mod registration;
use cancellation::Cancellation;
pub use observed::ObservedDocumentEffectError;
pub use observed_show::StagedForwardError;
pub(super) use registration::Registration;

enum PendingInput {
    Document(EventBatch),
    Combined(EventBatch, Vec<SelectionDialogEvent>),
}

impl WorkspaceEffectScope {
    pub(super) fn with_staging(mut self, staging: Option<Rc<Queue>>) -> Self {
        self.staging = staging;
        self
    }
}

pub(super) struct Queue {
    open: Cell<bool>,
    taken: Cell<bool>,
    captured: Cell<bool>,
    pending: Cell<Vec<PendingDocumentEffect>>,
    cancellations: Cell<Vec<Weak<Cancellation>>>,
}

impl Default for Queue {
    fn default() -> Self {
        Self {
            open: Cell::new(true),
            taken: Cell::new(false),
            captured: Cell::new(false),
            pending: Cell::new(Vec::new()),
            cancellations: Cell::new(Vec::new()),
        }
    }
}

impl Queue {
    pub(super) fn enqueue(
        self: &Rc<Self>,
        scope: WorkspaceEffectScope,
        revision: u64,
        batch: EventBatch,
        delivery: Option<DeliveryAttempt>,
    ) -> Result<(), KucOpaqueHostEffectError> {
        self.push(scope, revision, PendingInput::Document(batch), delivery)
    }

    pub(super) fn enqueue_combined(
        self: &Rc<Self>,
        scope: WorkspaceEffectScope,
        revision: u64,
        batch: EventBatch,
        events: Vec<SelectionDialogEvent>,
        delivery: Option<DeliveryAttempt>,
    ) -> Result<(), KucOpaqueHostEffectError> {
        self.push(
            scope,
            revision,
            PendingInput::Combined(batch, events),
            delivery,
        )
    }

    fn push(
        self: &Rc<Self>,
        scope: WorkspaceEffectScope,
        revision: u64,
        input: PendingInput,
        delivery: Option<DeliveryAttempt>,
    ) -> Result<(), KucOpaqueHostEffectError> {
        if !self.open.get() || self.taken.get() {
            scope.reject_closed(delivery);
            return Ok(());
        }
        let cancellation = Rc::new(Cancellation::new(scope.with_staging(None), delivery));
        let mut cancellations = self.cancellations.take();
        cancellations.push(Rc::downgrade(&cancellation));
        self.cancellations.set(cancellations);
        let mut pending = self.pending.take();
        pending.push(PendingDocumentEffect {
            cancellation,
            revision,
            input: Some(input),
        });
        self.pending.set(pending);
        Ok(())
    }
}

pub struct StagedDocumentFrame {
    queue: Rc<Queue>,
}

impl StagedDocumentFrame {
    pub fn take(&self) -> Result<Vec<PendingDocumentEffect>, WorkspaceProjectionError> {
        if !self.queue.open.get() || self.queue.taken.replace(true) {
            return Err(WorkspaceProjectionError::StagedFrameClosed);
        }
        Ok(self.queue.pending.take())
    }

    pub fn discard(self) {}
}

impl Drop for StagedDocumentFrame {
    fn drop(&mut self) {
        self.queue.open.set(false);
        for cancellation in self
            .queue
            .cancellations
            .take()
            .into_iter()
            .filter_map(|entry| entry.upgrade())
        {
            cancellation.reject();
        }
        drop(self.queue.pending.take());
    }
}

pub struct PendingDocumentEffect {
    cancellation: Rc<Cancellation>,
    revision: u64,
    input: Option<PendingInput>,
}

impl PendingDocumentEffect {
    pub fn consume(mut self) -> Result<(), KucOpaqueHostEffectError> {
        let Some(input) = self.input.take() else {
            return Err(KucOpaqueHostEffectError);
        };
        self.cancellation.consume(self.revision, input)
    }
}

impl Drop for PendingDocumentEffect {
    fn drop(&mut self) {
        self.cancellation.reject();
    }
}

#[cfg(test)]
mod tests;
