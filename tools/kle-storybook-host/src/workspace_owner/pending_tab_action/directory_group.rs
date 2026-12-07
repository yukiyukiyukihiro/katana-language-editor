use super::{
    PendingTabAction, WorkspaceAppOwner, WorkspaceOwnerFault, WorkspaceTabOutcome,
    WorkspaceTabRejection,
};
use std::path::PathBuf;

#[derive(Clone)]
pub(in crate::workspace_owner) enum PendingDirectoryGroup {
    Create {
        directory: PathBuf,
        members: Vec<PathBuf>,
    },
    Add {
        group: String,
        members: Vec<PathBuf>,
        group_model_generation: uuid::Uuid,
    },
}

impl WorkspaceAppOwner {
    pub fn queue_tab_group_creation_many(
        &mut self,
        directory: PathBuf,
        members: Vec<PathBuf>,
    ) -> bool {
        if members.is_empty() {
            return false;
        }
        self.pending_tab_action
            .set(PendingTabAction::DirectoryGroup(
                PendingDirectoryGroup::Create { directory, members },
            ));
        true
    }

    pub fn queue_tab_group_add_many(&mut self, group: String, members: Vec<PathBuf>) -> bool {
        if members.is_empty() || !self.has_directory_group_target(&group) {
            return false;
        }
        self.pending_tab_action
            .set(PendingTabAction::DirectoryGroup(
                PendingDirectoryGroup::Add {
                    group,
                    members,
                    group_model_generation: self.group_model_generation,
                },
            ));
        true
    }

    fn has_directory_group_target(&self, group: &str) -> bool {
        self.context
            .groups
            .groups()
            .iter()
            .any(|current| current.id == group && !current.is_demo())
    }
}

impl PendingDirectoryGroup {
    pub(super) fn apply(
        self,
        owner: &mut WorkspaceAppOwner,
    ) -> Result<WorkspaceTabOutcome, WorkspaceOwnerFault> {
        match self {
            Self::Create { directory, members } => {
                let name = match directory.file_name() {
                    Some(name) => name.to_string_lossy().into_owned(),
                    None => String::new(),
                };
                owner
                    .create_group_and_open(name, "#4A90D9".into(), members)
                    .map(WorkspaceTabOutcome::Creation)
            }
            Self::Add {
                group,
                members,
                group_model_generation,
            } => Self::apply_add(owner, &group, members, group_model_generation),
        }
    }

    fn apply_add(
        owner: &mut WorkspaceAppOwner,
        group: &str,
        members: Vec<PathBuf>,
        generation: uuid::Uuid,
    ) -> Result<WorkspaceTabOutcome, WorkspaceOwnerFault> {
        if !owner.has_directory_group_target(group) {
            return Ok(WorkspaceTabOutcome::Rejected(
                WorkspaceTabRejection::UnknownTarget,
            ));
        }
        if owner.group_model_generation != generation {
            return Ok(WorkspaceTabOutcome::Rejected(
                WorkspaceTabRejection::QueuedGroupProjectionChanged,
            ));
        }
        owner
            .add_group_and_open(group, members)
            .map(WorkspaceTabOutcome::Membership)
    }
}

#[cfg(test)]
#[path = "directory_group/persisted_test_support.rs"]
mod persisted_test_support;

#[cfg(test)]
#[path = "directory_group/deferred_ungroup_tests.rs"]
mod deferred_ungroup_tests;
#[cfg(test)]
#[path = "directory_group/scanned_case_tests.rs"]
mod scanned_case_tests;
#[cfg(test)]
#[path = "directory_group/admission_tests.rs"]
mod tests;
