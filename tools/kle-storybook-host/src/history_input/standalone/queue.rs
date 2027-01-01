use crate::{
    HostError,
    event_batch::EventBatch,
    search_navigation::delivery::{DeliveryAttempt, ProjectionDelivery},
};
use katana_ui_core::egui::text_command_surface::{
    KucOpaqueHostEffectBatch, KucOpaqueHostEffectError,
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

#[derive(Clone, Default)]
pub(crate) struct Registration(Rc<RefCell<Weak<Queue>>>);

#[derive(Default)]
enum Phase {
    #[default]
    Open,
    Armed,
    Delivered(Disposition),
    Closed,
}

#[derive(Default)]
pub(crate) struct Queue(Cell<Phase>);

pub(super) enum Disposition {
    Idle,
    Effect(Pending),
}

impl Disposition {
    pub(super) fn accept(&mut self) {
        if let Self::Effect(pending) = self {
            pending.delivery = None;
        }
    }
}

pub(super) struct Pending {
    pub(super) batch: Option<EventBatch>,
    pub(super) delivery: Option<DeliveryAttempt>,
}

impl Registration {
    pub(super) fn begin(&self) -> Result<Rc<Queue>, HostError> {
        let mut current = self
            .0
            .try_borrow_mut()
            .map_err(|_| HostError::StateBorrowConflict)?;
        if current.upgrade().is_some() {
            return Err(HostError::PendingHistoryInput);
        }
        let queue = Rc::new(Queue::default());
        *current = Rc::downgrade(&queue);
        Ok(queue)
    }
}

impl Queue {
    pub(super) fn arm(&self) -> Result<(), HostError> {
        if !matches!(self.0.replace(Phase::Closed), Phase::Open) {
            return Err(HostError::InvalidHistoryObservation);
        }
        self.0.set(Phase::Armed);
        Ok(())
    }

    pub(super) fn claim(&self) -> Result<Disposition, HostError> {
        match self.0.replace(Phase::Closed) {
            Phase::Delivered(value) => Ok(value),
            _ => Err(HostError::InvalidHistoryObservation),
        }
    }

    pub(crate) fn effect(
        queue: Weak<Self>,
        batch: EventBatch,
        delivery: ProjectionDelivery,
    ) -> KucOpaqueHostEffectBatch {
        KucOpaqueHostEffectBatch::from_handler(move || {
            let queue = queue.upgrade().ok_or(KucOpaqueHostEffectError)?;
            if !matches!(queue.0.replace(Phase::Closed), Phase::Armed) {
                return Err(KucOpaqueHostEffectError);
            }
            let value = if batch.is_empty() {
                Disposition::Idle
            } else {
                Disposition::Effect(Pending {
                    delivery: Some(delivery.capture(&batch.text)),
                    batch: Some(batch),
                })
            };
            queue.0.set(Phase::Delivered(value));
            Ok(())
        })
    }
}

impl Drop for Pending {
    fn drop(&mut self) {
        if let Some(delivery) = self.delivery.take() {
            delivery.reject();
        }
    }
}

#[cfg(test)]
mod tests;
