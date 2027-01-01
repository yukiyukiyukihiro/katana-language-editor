use super::{
    PendingTabAction, WorkspaceAppOwner, WorkspaceOwnerFault, WorkspaceTabOutcome,
    WorkspaceTabRejection,
};
use std::path::{Path, PathBuf};
use uuid::Uuid;

impl WorkspaceAppOwner {
    pub fn queue_tab_group_creation(&mut self, path: PathBuf) {
        self.pending_tab_action.set(PendingTabAction::CreateGroup {
            identity: None,
            path,
        });
    }

    pub(in crate::workspace_owner) fn queue_tab_group_creation_admitted(
        &mut self,
        identity: Uuid,
        path: PathBuf,
    ) {
        self.pending_tab_action.set(PendingTabAction::CreateGroup {
            identity: Some(identity),
            path,
        });
    }

    pub fn pending_tab_group_creation(&self) -> Option<&Path> {
        match &self.pending_tab_action.action {
            PendingTabAction::CreateGroup { path, .. } => Some(path),
            _ => None,
        }
    }

    pub(super) fn apply_pending_creation(
        &mut self,
        identity: Option<Uuid>,
        path: PathBuf,
    ) -> Result<WorkspaceTabOutcome, WorkspaceOwnerFault> {
        if let Some(identity) = identity
            && let Err(rejection) = self.validate_tab_record(identity, &path)
        {
            return Ok(WorkspaceTabOutcome::Rejected(rejection));
        }
        self.create_group_and_open(String::new(), "#4A90D9".into(), vec![path])
            .map(WorkspaceTabOutcome::Creation)
    }

    pub(super) fn validate_tab_record(
        &self,
        identity: Uuid,
        path: &Path,
    ) -> Result<(), WorkspaceTabRejection> {
        let slot = self
            .resolve_record_slot(identity)
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        let (_, current, pinned) = self
            .coordinator
            .registry_for_owner()
            .owner_tab_record(slot)
            .ok_or(WorkspaceTabRejection::UnknownTarget)?;
        if current != path {
            return Err(WorkspaceTabRejection::UnknownTarget);
        }
        if pinned {
            return Err(WorkspaceTabRejection::OperationNotOffered);
        }
        Ok(())
    }
}
