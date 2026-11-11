use kle_storybook_host::PendingDocumentOpenReport;
use kle_storybook_host::{WorkspaceOperation, WorkspaceOwnerFault};

pub(crate) type PollOperation =
    Result<WorkspaceOperation<PendingDocumentOpenReport>, WorkspaceOwnerFault>;

pub(crate) struct WorkspacePollReport {
    pub(crate) frame: u64,
    pub(crate) operation: PollOperation,
    pub(crate) repaint_requested: bool,
}

pub(crate) struct WorkspaceReports {
    pub(crate) last_empty: Option<WorkspacePollReport>,
    pub(crate) claimed_count: usize,
    pub(crate) empty_count: usize,
}

impl WorkspaceReports {
    pub(super) fn new() -> Self {
        Self {
            last_empty: None,
            claimed_count: 0,
            empty_count: 0,
        }
    }

    pub(super) fn observe(
        &mut self,
        frame: u64,
        operation: PollOperation,
        repaint_requested: bool,
    ) -> Option<WorkspacePollReport> {
        self.claimed_count = self.claimed_count.saturating_add(1);
        let empty = matches!(&operation, Ok(op) if op.binding_epoch.is_ok()
            && op.outcome.popped.is_none() && op.outcome.selection.is_none()
            && !op.outcome.repaint_required);
        let report = WorkspacePollReport {
            frame,
            operation,
            repaint_requested,
        };
        if empty {
            self.empty_count = self.empty_count.saturating_add(1);
            self.last_empty = Some(report);
            None
        } else {
            Some(report)
        }
    }
}

impl std::fmt::Debug for WorkspacePollReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut debug = f.debug_struct("WorkspacePollReport");
        debug
            .field("frame", &self.frame)
            .field("repaint_requested", &self.repaint_requested);
        match &self.operation {
            Ok(operation) => debug
                .field("outcome", &operation.outcome)
                .field("binding_epoch", &operation.binding_epoch),
            Err(error) => debug.field("owner_fault", error),
        };
        debug.finish()
    }
}

pub(super) fn fault(operation: &PollOperation) -> Option<WorkspaceOwnerFault> {
    match operation {
        Err(fault) => Some(*fault),
        Ok(operation) => operation.binding_epoch.as_ref().err().copied(),
    }
}
