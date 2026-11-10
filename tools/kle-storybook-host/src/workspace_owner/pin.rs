use super::{WorkspaceAppOwner, WorkspaceOperation, WorkspaceOwnerFault};
use crate::{DocumentAdmissionError, WorkspaceSaveReport};

#[derive(Debug)]
pub struct WorkspacePinReport {
    pub pinned: Option<bool>,
    pub persistence: Result<WorkspaceSaveReport, DocumentAdmissionError>,
}

impl WorkspaceAppOwner {
    pub fn toggle_pin(
        &mut self,
        index: usize,
    ) -> Result<WorkspaceOperation<WorkspacePinReport>, WorkspaceOwnerFault> {
        self.run(|owner| {
            let pinned = owner
                .coordinator
                .toggle_pin_for_owner(index, &mut owner.context.groups);
            WorkspacePinReport {
                pinned,
                persistence: owner.save_owner(),
            }
        })
    }
}
