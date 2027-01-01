use super::{WorkspaceAppOwner, WorkspaceCloseReport, WorkspaceOperation, WorkspaceOwnerFault};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkspaceCloseRequest {
    request: Uuid,
    record: Uuid,
    raw_index: usize,
}

impl WorkspaceCloseRequest {
    pub(super) fn new(record: Uuid, raw_index: usize) -> Self {
        Self {
            request: Uuid::new_v4(),
            record,
            raw_index,
        }
    }

    pub(super) fn record_identity(self) -> Uuid {
        self.record
    }

    pub(super) fn raw_index(self) -> usize {
        self.raw_index
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum WorkspaceCloseRequestError {
    #[error("close request does not match the current pending request")]
    RequestMismatch,
    #[error("the document record for the pending close request no longer exists")]
    MissingDocument,
}

impl WorkspaceAppOwner {
    pub fn confirm_close_request(
        &mut self,
        request: WorkspaceCloseRequest,
    ) -> Result<
        WorkspaceOperation<Result<WorkspaceCloseReport, WorkspaceCloseRequestError>>,
        WorkspaceOwnerFault,
    > {
        let slot = match self.matching_close_slot(request) {
            Ok(slot) => slot,
            Err(error) => return self.close_request_rejection(error),
        };
        self.run(|owner| {
            owner.pending_close_confirm = None;
            let mut report = owner.force_close_model(slot);
            owner.after_tab_close(&mut report);
            Ok(report)
        })
    }

    pub fn cancel_close_request(
        &mut self,
        request: WorkspaceCloseRequest,
    ) -> Result<WorkspaceOperation<Result<(), WorkspaceCloseRequestError>>, WorkspaceOwnerFault>
    {
        if let Err(error) = self.matching_close_slot(request) {
            return self.close_request_rejection(error);
        }
        self.run(|owner| {
            owner.pending_close_confirm = None;
            Ok(())
        })
    }

    fn close_request_rejection<T>(
        &self,
        error: WorkspaceCloseRequestError,
    ) -> Result<WorkspaceOperation<Result<T, WorkspaceCloseRequestError>>, WorkspaceOwnerFault>
    {
        let epoch = self.coordinator.owner_binding.epoch()?;
        Ok(WorkspaceOperation {
            outcome: Err(error),
            binding_epoch: Ok(epoch),
        })
    }

    fn matching_close_slot(
        &self,
        request: WorkspaceCloseRequest,
    ) -> Result<usize, WorkspaceCloseRequestError> {
        if self.pending_close_confirm != Some(request) {
            return Err(WorkspaceCloseRequestError::RequestMismatch);
        }
        self.pending_close_slot()
            .ok_or(WorkspaceCloseRequestError::MissingDocument)
    }
}
