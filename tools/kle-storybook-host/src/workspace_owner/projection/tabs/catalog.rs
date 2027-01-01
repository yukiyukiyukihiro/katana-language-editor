use super::palette::PaletteChoice;
use katana_ui_core::egui::text_command_surface::{
    TabStripCorrelation, TabStripGroupTarget, TabStripProjection, TabStripTabTarget,
};
use std::path::PathBuf;
use uuid::Uuid;

mod build;
mod generation;
mod resolve;
pub(super) mod semantic_key;

pub(super) struct TabRow {
    pub(super) target: TabStripTabTarget,
    pub(super) identity: Uuid,
    pub(super) path: PathBuf,
    pub(super) group: Option<String>,
    pub(super) label: String,
    pub(super) active: bool,
    pub(super) dirty: bool,
    pub(super) pinned: bool,
    pub(super) virtual_path: bool,
}

pub(super) struct GroupRow {
    pub(super) target: TabStripGroupTarget,
    pub(super) id: String,
    pub(super) name: String,
    pub(super) collapsed: bool,
    pub(super) color_hex: String,
    pub(super) rename_offered: bool,
    pub(super) inline_rename_requested: bool,
    pub(super) members: Vec<usize>,
    pub(super) member_paths: Vec<String>,
}

pub(super) enum RootRow {
    Tab(usize),
    Group(usize),
}

pub(in crate::workspace_owner::projection) struct TabCatalog {
    pub(super) tabs: Vec<TabRow>,
    pub(super) groups: Vec<GroupRow>,
    pub(super) order: Vec<RootRow>,
    pub(super) correlation: TabStripCorrelation,
    pub(super) colors: Vec<PaletteChoice>,
    pub(super) document_count: usize,
    pub(super) restore_offered: bool,
    pub(super) drag_offered: bool,
}

impl TabCatalog {
    /// WHY: 履歴候補のdirtyは実sourceを変更せず、凍結済みtab投影だけへ反映する。
    pub(in crate::workspace_owner::projection) fn history_presentation(
        &mut self,
        revision: u64,
        active_dirty: bool,
    ) -> Result<TabStripProjection, crate::HostError> {
        let active = self
            .tabs
            .iter_mut()
            .find(|tab| tab.active)
            .ok_or_else(|| crate::HostError::Projection("active tab disappeared".into()))?;
        active.dirty = active_dirty;
        Ok(self.presentation(revision))
    }

    pub(in crate::workspace_owner::projection::tabs) fn semantic_key(
        &self,
    ) -> semantic_key::CatalogSemanticKey {
        semantic_key::CatalogSemanticKey {
            tabs: self.tabs.iter().map(semantic_key::tab_key).collect(),
            groups: self.groups.iter().map(semantic_key::group_key).collect(),
            root_order: self
                .order
                .iter()
                .map(semantic_key::root_order_key)
                .collect(),
            document_count: self.document_count,
            restore_offered: self.restore_offered,
            drag_offered: self.drag_offered,
        }
    }
}
