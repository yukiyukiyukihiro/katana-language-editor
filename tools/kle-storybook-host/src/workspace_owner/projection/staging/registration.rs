use super::{Queue, SealedPhase, StagedDocumentFrame, WorkspaceProjectionError};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

#[derive(Clone, Default)]
pub(in crate::workspace_owner::projection) struct Registration(pub(super) Rc<RefCell<Weak<Queue>>>);

impl Default for Queue {
    fn default() -> Self {
        Self {
            open: Cell::new(true),
            taken: Cell::new(false),
            captured: Cell::new(false),
            pending: Cell::new(Vec::new()),
            cancellations: Cell::new(Vec::new()),
            sealed: None,
        }
    }
}

impl Registration {
    pub(super) fn same_registration(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    pub(in crate::workspace_owner::projection) fn begin(
        &self,
    ) -> Result<StagedDocumentFrame, WorkspaceProjectionError> {
        self.begin_queue(Queue::default())
    }

    pub(super) fn begin_sealed(&self) -> Result<StagedDocumentFrame, WorkspaceProjectionError> {
        self.begin_queue(Queue {
            sealed: Some(SealedPhase::Open.into()),
            ..Queue::default()
        })
    }

    fn begin_queue(&self, queue: Queue) -> Result<StagedDocumentFrame, WorkspaceProjectionError> {
        let mut slot = self
            .0
            .try_borrow_mut()
            .map_err(|_| WorkspaceProjectionError::StagedFrameBorrow)?;
        if slot
            .upgrade()
            .is_some_and(|queue| queue.open.get() || queue.sealed.is_some())
        {
            return Err(WorkspaceProjectionError::StagedFrameAlreadyOpen);
        }
        let queue = Rc::new(queue);
        *slot = Rc::downgrade(&queue);
        Ok(StagedDocumentFrame { queue })
    }

    pub(in crate::workspace_owner::projection) fn capture(
        &self,
    ) -> Result<Option<Rc<Queue>>, WorkspaceProjectionError> {
        let slot = self
            .0
            .try_borrow()
            .map_err(|_| WorkspaceProjectionError::StagedFrameBorrow)?;
        let queue = slot
            .upgrade()
            .filter(|queue| queue.open.get() && queue.sealed.is_none());
        if let Some(queue) = &queue {
            queue.captured.set(true);
        }
        Ok(queue)
    }

    pub(super) fn matches_captured(
        &self,
        expected: &Rc<Queue>,
    ) -> Result<bool, WorkspaceProjectionError> {
        let slot = self
            .0
            .try_borrow()
            .map_err(|_| WorkspaceProjectionError::StagedFrameBorrow)?;
        let Some(queue) = slot.upgrade().filter(|queue| queue.open.get()) else {
            return Ok(false);
        };
        if !Rc::ptr_eq(&queue, expected) || !queue.captured.get() || queue.taken.get() {
            return Ok(false);
        }
        let pending = queue.pending.take();
        let empty = pending.is_empty();
        queue.pending.set(pending);
        Ok(empty)
    }
}
