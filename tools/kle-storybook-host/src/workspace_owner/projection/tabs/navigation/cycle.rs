use super::super::{WorkspaceTabOutcome, WorkspaceTabPort, WorkspaceTabRejection};
use crate::WorkspaceAppOwner;

impl WorkspaceTabPort {
    pub(in crate::workspace_owner::projection::tabs) fn navigate(
        &self,
        owner: &mut WorkspaceAppOwner,
        next: bool,
    ) -> Result<WorkspaceTabOutcome, WorkspaceTabRejection> {
        if self.catalog.document_count <= 1 {
            return Err(WorkspaceTabRejection::OperationNotOffered);
        }
        let registry = owner.coordinator.registry_for_owner();
        let count = registry.open_count();
        if count <= 1 {
            return Err(WorkspaceTabRejection::OperationNotOffered);
        }
        let Some(index) = registry.owner_raw_active().0 else {
            return Ok(WorkspaceTabOutcome::Unchanged);
        };
        let destination = Self::cyclic_destination(index, count, next);
        let path = registry
            .owner_tab_record(destination)
            .map(|(_, path, _)| path.to_owned())
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        owner.queue_tab_selection(path.clone());
        Ok(WorkspaceTabOutcome::SelectionQueued(path))
    }

    fn cyclic_destination(index: usize, count: usize, next: bool) -> usize {
        let current = index % count;
        if next {
            if current == count - 1 { 0 } else { current + 1 }
        } else if current == 0 {
            count - 1
        } else {
            current - 1
        }
    }
}
