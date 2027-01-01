use super::{
    PendingTabAction, WorkspaceAppOwner, WorkspaceOwnerFault, WorkspaceTabOutcome,
    WorkspaceTabRejection,
};
use crate::GroupLifecycleAction;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Clone, Copy)]
pub(in crate::workspace_owner) struct MembershipAuthority {
    tab: Uuid,
    groups: Uuid,
}

#[derive(Clone)]
pub(in crate::workspace_owner) enum PendingMembership {
    Add {
        group: String,
        authority: Option<MembershipAuthority>,
        path: PathBuf,
    },
    Remove {
        authority: Option<MembershipAuthority>,
        path: PathBuf,
    },
}

impl WorkspaceAppOwner {
    pub fn queue_tab_group_add(&mut self, group: String, path: PathBuf) {
        self.pending_tab_action
            .set(PendingTabAction::Membership(PendingMembership::Add {
                group,
                authority: None,
                path,
            }));
    }

    pub(in crate::workspace_owner) fn queue_tab_group_add_admitted(
        &mut self,
        group: String,
        identity: Uuid,
        path: PathBuf,
    ) {
        self.pending_tab_action
            .set(PendingTabAction::Membership(PendingMembership::Add {
                group,
                authority: Some(self.membership_authority(identity)),
                path,
            }));
    }

    pub fn pending_tab_group_add(&self) -> Option<(&str, &Path)> {
        match &self.pending_tab_action.action {
            PendingTabAction::Membership(PendingMembership::Add { group, path, .. }) => {
                Some((group, path))
            }
            _ => None,
        }
    }

    pub fn queue_tab_group_removal(&mut self, path: PathBuf) {
        self.pending_tab_action
            .set(PendingTabAction::Membership(PendingMembership::Remove {
                authority: None,
                path,
            }));
    }

    pub(in crate::workspace_owner) fn queue_tab_group_removal_admitted(
        &mut self,
        identity: Uuid,
        path: PathBuf,
    ) {
        self.pending_tab_action
            .set(PendingTabAction::Membership(PendingMembership::Remove {
                authority: Some(self.membership_authority(identity)),
                path,
            }));
    }

    pub fn pending_tab_group_removal(&self) -> Option<&Path> {
        match &self.pending_tab_action.action {
            PendingTabAction::Membership(PendingMembership::Remove { path, .. }) => Some(path),
            _ => None,
        }
    }

    pub(super) fn apply_pending_membership(
        &mut self,
        action: PendingMembership,
    ) -> Result<WorkspaceTabOutcome, WorkspaceOwnerFault> {
        let (authority, path) = match &action {
            PendingMembership::Add {
                authority, path, ..
            }
            | PendingMembership::Remove { authority, path } => (*authority, path),
        };
        if let Some(authority) = authority
            && let Err(rejection) = self.validate_tab_record(authority.tab, path)
        {
            return Ok(WorkspaceTabOutcome::Rejected(rejection));
        }
        match action {
            PendingMembership::Add { group, path, .. } => {
                self.apply_pending_group_add(&group, path, authority)
            }
            PendingMembership::Remove { .. } if self.membership_groups_changed(authority) => Ok(
                WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::QueuedGroupProjectionChanged),
            ),
            PendingMembership::Remove { path, .. } => self
                .apply_group_lifecycle(GroupLifecycleAction::RemoveMember { path })
                .map(WorkspaceTabOutcome::Group),
        }
    }

    fn apply_pending_group_add(
        &mut self,
        group: &str,
        path: PathBuf,
        authority: Option<MembershipAuthority>,
    ) -> Result<WorkspaceTabOutcome, WorkspaceOwnerFault> {
        if authority.is_some()
            && !self
                .context
                .groups
                .groups()
                .iter()
                .any(|current| current.id == group && !current.is_demo())
        {
            return Ok(WorkspaceTabOutcome::Rejected(
                WorkspaceTabRejection::UnknownTarget,
            ));
        }
        if self.membership_groups_changed(authority) {
            return Ok(WorkspaceTabOutcome::Rejected(
                WorkspaceTabRejection::QueuedGroupProjectionChanged,
            ));
        }
        self.add_group_and_open(group, vec![path])
            .map(WorkspaceTabOutcome::Membership)
    }

    fn membership_authority(&self, tab: Uuid) -> MembershipAuthority {
        MembershipAuthority {
            tab,
            groups: self.group_model_generation,
        }
    }

    fn membership_groups_changed(&self, authority: Option<MembershipAuthority>) -> bool {
        authority.is_some_and(|authority| authority.groups != self.group_model_generation)
    }
}
