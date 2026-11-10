use super::{Queue, StagedDocumentFrame, WorkspaceProjectionError};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

#[derive(Clone, Default)]
pub(in crate::workspace_owner::projection) struct Registration(pub(super) Rc<RefCell<Weak<Queue>>>);

impl Registration {
    pub(in crate::workspace_owner::projection) fn begin(
        &self,
    ) -> Result<StagedDocumentFrame, WorkspaceProjectionError> {
        let mut slot = self
            .0
            .try_borrow_mut()
            .map_err(|_| WorkspaceProjectionError::StagedFrameBorrow)?;
        if slot.upgrade().is_some_and(|queue| queue.open.get()) {
            return Err(WorkspaceProjectionError::StagedFrameAlreadyOpen);
        }
        let queue = Rc::new(Queue::default());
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
        let queue = slot.upgrade().filter(|queue| queue.open.get());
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
