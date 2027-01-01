use crate::{
    DirectDocumentRestoreReport, DocumentAdmissionError, DocumentReorderReport,
    DocumentSelectionReport, GroupDocumentAddReport, GroupDocumentCreateReport,
    GroupLifecycleAction, GroupPopupActionSelectionError, TextReorderError, WorkspaceCloseReport,
    WorkspaceOperation, WorkspaceOwnerFault, WorkspacePinReport, WorkspaceSaveReport,
};
use std::{cell::Cell, collections::VecDeque, rc::Rc};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceTabRejection {
    OwnerDropped,
    OwnerBorrow,
    HostBorrow,
    WrongCorrelation,
    OldProjection,
    BindingChanged,
    UnknownTarget,
    OperationNotOffered,
    QueuedGroupProjectionChanged,
}

#[derive(Debug)]
pub enum WorkspaceTabOutcome {
    SelectionQueued(std::path::PathBuf),
    PinQueued(usize),
    CloseQueued(uuid::Uuid),
    BulkCloseQueued(crate::WorkspaceBulkClose),
    RestoreQueued,
    CreationQueued(std::path::PathBuf),
    MembershipQueued {
        group: String,
        path: std::path::PathBuf,
    },
    MembershipRemovalQueued(std::path::PathBuf),
    Selection(WorkspaceOperation<DocumentSelectionReport>),
    Close(WorkspaceOperation<WorkspaceCloseReport>),
    Pin(WorkspaceOperation<WorkspacePinReport>),
    Group(WorkspaceOperation<Result<WorkspaceSaveReport, DocumentAdmissionError>>),
    Membership(WorkspaceOperation<GroupDocumentAddReport>),
    Creation(WorkspaceOperation<GroupDocumentCreateReport>),
    GroupQueued(GroupLifecycleAction),
    GroupQueueRejected(GroupPopupActionSelectionError),
    DragStarted,
    DragCancelled,
    DragRevoked,
    ReorderQueued,
    ReorderReport(WorkspaceOperation<Result<DocumentReorderReport, TextReorderError>>),
    Restore(WorkspaceOperation<Option<DirectDocumentRestoreReport>>),
    Unchanged,
    Rejected(WorkspaceTabRejection),
    Fault(WorkspaceOwnerFault),
    GroupAuthorizationFault(crate::HostError),
    DeliveryFault(crate::WorkspaceProjectionError),
}

#[derive(Clone, Default)]
pub struct WorkspaceTabLog(Rc<Cell<VecDeque<WorkspaceTabOutcome>>>);

impl WorkspaceTabLog {
    pub fn drain(&self) -> Vec<WorkspaceTabOutcome> {
        self.0.take().into_iter().collect()
    }

    pub(in crate::workspace_owner::projection) fn record(&self, outcome: WorkspaceTabOutcome) {
        let mut records = self.0.take();
        records.push_back(outcome);
        self.0.set(records);
    }
}
