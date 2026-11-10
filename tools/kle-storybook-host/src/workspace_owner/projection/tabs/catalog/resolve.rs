use super::TabCatalog;
use crate::workspace_owner::tab_order::derive_tab_order;
use crate::{WorkspaceAppOwner, WorkspaceTabEntry};
use katana_ui_core::egui::text_command_surface::{TabStripGroupTarget, TabStripTabTarget};

impl TabCatalog {
    pub(in crate::workspace_owner::projection::tabs) fn resolve_tab(
        &self,
        owner: &WorkspaceAppOwner,
        target: &TabStripTabTarget,
    ) -> Option<usize> {
        let tab = self.tabs.iter().find(|tab| &tab.target == target)?;
        let registry = owner.coordinator.registry_for_owner();
        let index = Self::registry_index(registry, tab)?;
        let groups = owner.context.groups.groups();
        let documents = registry.owner_documents();
        let is_current = derive_tab_order(&documents, groups)
            .into_iter()
            .any(|entry| Self::entry_matches(entry, index, tab.group.as_deref(), groups));
        is_current.then_some(index)
    }

    fn registry_index(
        registry: &crate::TextDocumentRegistry,
        tab: &super::TabRow,
    ) -> Option<usize> {
        (0..registry.open_count()).find(|&index| {
            registry
                .owner_tab_record(index)
                .is_some_and(|(identity, path, _)| identity == tab.identity && path == tab.path)
        })
    }

    fn entry_matches(
        entry: WorkspaceTabEntry,
        expected_index: usize,
        expected_group: Option<&str>,
        groups: &[crate::TextTabGroup],
    ) -> bool {
        match entry {
            WorkspaceTabEntry::Document {
                document_index,
                group_index,
            } => {
                document_index == expected_index
                    && group_index.map(|group| groups[group].id.as_str()) == expected_group
            }
            WorkspaceTabEntry::GroupHeader { .. } => false,
        }
    }

    pub(in crate::workspace_owner::projection::tabs) fn resolve_group<'a>(
        &'a self,
        owner: &WorkspaceAppOwner,
        target: &TabStripGroupTarget,
    ) -> Option<&'a str> {
        let group = self.groups.iter().find(|group| &group.target == target)?;
        owner
            .context
            .groups
            .groups()
            .iter()
            .any(|current| current.id == group.id)
            .then_some(group.id.as_str())
    }
}
