use super::{GroupRow, RootRow, TabCatalog, TabRow};
use crate::workspace_owner::tab_order::derive_tab_order;
use crate::{HostError, WorkspaceAppOwner, WorkspaceTabEntry};
use katana_ui_core::egui::text_command_surface::{
    TabStripCorrelation, TabStripGroupTarget, TabStripTabTarget,
};
use uuid::Uuid;

impl TabCatalog {
    pub(in crate::workspace_owner::projection::tabs) fn new(
        owner: &WorkspaceAppOwner,
    ) -> Result<Self, HostError> {
        let registry = owner.coordinator.registry_for_owner();
        let documents = registry.owner_documents();
        let groups = owner.context.groups.groups();
        let mut catalog = Self {
            tabs: Vec::new(),
            groups: Self::build_groups(groups, owner.pending_inline_rename_group())?,
            order: Vec::new(),
            correlation: TabStripCorrelation::from_opaque_bytes(Uuid::new_v4().as_bytes().to_vec()),
            colors: super::super::palette::PaletteChoice::all(),
            document_count: registry.open_count(),
            restore_offered: registry.recently_closed().next().is_some(),
            drag_offered: true,
        };
        for entry in derive_tab_order(&documents, groups) {
            catalog.append_ordered_entry(owner, entry)?;
        }
        Ok(catalog)
    }

    fn build_groups(
        groups: &[crate::TextTabGroup],
        requested: Option<&str>,
    ) -> Result<Vec<GroupRow>, HostError> {
        groups
            .iter()
            .enumerate()
            .map(|(group_index, group)| Self::group_row(group, group_index, requested))
            .collect()
    }

    fn group_row(
        group: &crate::TextTabGroup,
        group_index: usize,
        requested: Option<&str>,
    ) -> Result<GroupRow, HostError> {
        Ok(GroupRow {
            target: TabStripGroupTarget::from_opaque_bytes(Self::encode(&(
                "kle-group-v2",
                &group.id,
                group_index,
            ))?),
            id: group.id.clone(),
            name: group.name.clone(),
            collapsed: group.collapsed,
            color_hex: group.color_hex.clone(),
            rename_offered: true,
            inline_rename_requested: requested == Some(group.id.as_str()),
            members: Vec::new(),
            member_paths: group.members.clone(),
        })
    }

    fn append_ordered_entry(
        &mut self,
        owner: &WorkspaceAppOwner,
        entry: WorkspaceTabEntry,
    ) -> Result<(), HostError> {
        match entry {
            WorkspaceTabEntry::GroupHeader { group_index } => {
                self.order.push(RootRow::Group(group_index));
            }
            WorkspaceTabEntry::Document {
                document_index,
                group_index,
            } => self.push_tab(owner, document_index, group_index)?,
        }
        Ok(())
    }

    fn push_tab(
        &mut self,
        owner: &WorkspaceAppOwner,
        document_index: usize,
        group_index: Option<usize>,
    ) -> Result<(), HostError> {
        let registry = owner.coordinator.registry_for_owner();
        let row = self.tab_row(registry, document_index, group_index)?;
        let row_index = self.tabs.len();
        self.tabs.push(row);
        self.attach_tab(row_index, group_index);
        Ok(())
    }

    fn tab_row(
        &self,
        registry: &crate::TextDocumentRegistry,
        document_index: usize,
        group_index: Option<usize>,
    ) -> Result<TabRow, HostError> {
        let (identity, path, pinned) = registry
            .owner_tab_record(document_index)
            .ok_or_else(|| HostError::Projection("tab record disappeared".into()))?;
        let group = group_index.map(|index| self.groups[index].id.clone());
        let row_index = self.tabs.len();
        let target = Self::tab_target(identity, &group, row_index, group_index)?;
        Ok(TabRow {
            target,
            identity,
            path: path.to_owned(),
            group,
            label: path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("untitled")
                .into(),
            active: registry.owner_raw_active().0 == Some(document_index),
            dirty: registry
                .owner_tab_dirty(document_index)?
                .ok_or_else(|| HostError::Projection("tab state disappeared".into()))?,
            pinned,
            virtual_path: path.to_string_lossy().starts_with("Katana://"),
        })
    }

    fn tab_target(
        identity: Uuid,
        group: &Option<String>,
        row_index: usize,
        group_index: Option<usize>,
    ) -> Result<TabStripTabTarget, HostError> {
        Ok(TabStripTabTarget::from_opaque_bytes(Self::encode(&(
            "kle-tab-v2",
            identity.to_string(),
            group,
            row_index,
            group_index,
        ))?))
    }

    fn attach_tab(&mut self, row_index: usize, group_index: Option<usize>) {
        if let Some(index) = group_index {
            self.groups[index].members.push(row_index);
        } else {
            self.order.push(RootRow::Tab(row_index));
        }
    }

    pub(super) fn encode(value: &impl serde::Serialize) -> Result<Vec<u8>, HostError> {
        serde_json::to_vec(value).map_err(|error| HostError::Projection(error.to_string()))
    }
}
