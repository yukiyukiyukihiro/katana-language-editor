use crate::{
    AppGroupStore, CallerOwnedDocuments, DocumentAdmissionError, TextTabGroups, WorkspaceSaveInput,
    WorkspaceSaveReport,
};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupLifecycleAction {
    Rename { id: String, name: String },
    Recolor { id: String, color_hex: String },
    Ungroup { id: String },
    RemoveMember { path: PathBuf },
    ToggleCollapse { id: String },
    Close { id: String },
}

pub struct GroupLifecycleSave<'a> {
    pub groups: &'a mut TextTabGroups,
    pub store: &'a AppGroupStore,
    pub documents: &'a mut CallerOwnedDocuments,
    pub workspace: &'a WorkspaceSaveInput,
    pub settings_save_error: &'a mut Option<String>,
}

impl super::WorkspaceNavigationCoordinator {
    pub fn apply_group_lifecycle(
        &mut self,
        action: GroupLifecycleAction,
        save: GroupLifecycleSave<'_>,
    ) -> Result<WorkspaceSaveReport, DocumentAdmissionError> {
        self.apply_group_model(action, &mut *save.groups);
        self.observe_owner_binding();
        save.store.save(
            &self.registry,
            &*save.groups,
            save.documents,
            save.workspace,
            save.settings_save_error,
        )
    }

    fn apply_group_model(&mut self, action: GroupLifecycleAction, groups: &mut TextTabGroups) {
        match action {
            GroupLifecycleAction::Rename { id, name } => groups.rename(&id, name),
            GroupLifecycleAction::Recolor { id, color_hex } => groups.recolor(&id, color_hex),
            GroupLifecycleAction::Ungroup { id } => groups.ungroup(&id),
            GroupLifecycleAction::RemoveMember { path } => groups.remove_member(&path),
            GroupLifecycleAction::ToggleCollapse { id } => {
                groups.toggle_collapse(&id, &mut self.registry)
            }
            GroupLifecycleAction::Close { id } => groups.close_group(&id, &mut self.registry),
        }
    }
}

#[cfg(test)]
#[path = "group_lifecycle/tests.rs"]
mod tests;
