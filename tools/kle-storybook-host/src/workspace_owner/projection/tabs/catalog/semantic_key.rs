use super::{GroupRow, RootRow, TabRow};
use std::path::PathBuf;
use uuid::Uuid;
mod display;
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::workspace_owner) struct CatalogSemanticKey {
    pub(in crate::workspace_owner) tabs: Vec<TabSemanticKey>,
    pub(in crate::workspace_owner) groups: Vec<GroupSemanticKey>,
    pub(in crate::workspace_owner) root_order: Vec<RootOrderKey>,
    pub(in crate::workspace_owner) document_count: usize,
    pub(in crate::workspace_owner) restore_offered: bool,
    pub(in crate::workspace_owner) drag_offered: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::workspace_owner) struct TabSemanticKey {
    pub(in crate::workspace_owner) identity: Uuid,
    pub(in crate::workspace_owner) path: PathBuf,
    pub(in crate::workspace_owner) group: Option<String>,
    pub(in crate::workspace_owner) label: String,
    pub(in crate::workspace_owner) active: bool,
    pub(in crate::workspace_owner) dirty: bool,
    pub(in crate::workspace_owner) pinned: bool,
    pub(in crate::workspace_owner) virtual_path: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::workspace_owner) struct GroupSemanticKey {
    pub(in crate::workspace_owner) id: String,
    pub(in crate::workspace_owner) name: String,
    pub(in crate::workspace_owner) collapsed: bool,
    pub(in crate::workspace_owner) color_hex: String,
    pub(in crate::workspace_owner) rename_offered: bool,
    pub(in crate::workspace_owner) members: Vec<usize>,
    pub(in crate::workspace_owner) member_paths: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::workspace_owner) enum RootOrderKey {
    Tab(usize),
    Group(usize),
}
pub(super) fn tab_key(tab: &TabRow) -> TabSemanticKey {
    TabSemanticKey {
        identity: tab.identity,
        path: tab.path.clone(),
        group: tab.group.clone(),
        label: tab.label.clone(),
        active: tab.active,
        dirty: tab.dirty,
        pinned: tab.pinned,
        virtual_path: tab.virtual_path,
    }
}
pub(super) fn group_key(group: &GroupRow) -> GroupSemanticKey {
    GroupSemanticKey {
        id: group.id.clone(),
        name: group.name.clone(),
        collapsed: group.collapsed,
        color_hex: group.color_hex.clone(),
        rename_offered: group.rename_offered,
        members: group.members.clone(),
        member_paths: group.member_paths.clone(),
    }
}
pub(super) fn root_order_key(entry: &RootRow) -> RootOrderKey {
    match entry {
        RootRow::Tab(index) => RootOrderKey::Tab(*index),
        RootRow::Group(index) => RootOrderKey::Group(*index),
    }
}
impl CatalogSemanticKey {
    pub(in crate::workspace_owner) fn rename_group(&mut self, id: &str, name: &str) -> bool {
        let Some(group) = self.groups.iter_mut().find(|group| group.id == id) else {
            return false;
        };
        group.name = name.to_owned();
        true
    }
}
#[cfg(test)]
mod tests {
    use super::{CatalogSemanticKey, GroupSemanticKey, RootOrderKey, TabSemanticKey};
    use crate::workspace_owner::projection::tabs::catalog::{
        GroupRow, RootRow, TabCatalog, TabRow,
    };
    use katana_ui_core::egui::text_command_surface::{
        TabStripCorrelation, TabStripGroupTarget, TabStripTabTarget,
    };
    use std::path::PathBuf;
    use uuid::Uuid;

    fn group(id: &str, name: &str, collapsed: bool) -> GroupSemanticKey {
        GroupSemanticKey {
            id: id.into(),
            name: name.into(),
            collapsed,
            color_hex: "#123456".into(),
            rename_offered: true,
            members: vec![0],
            member_paths: vec!["a.md".into()],
        }
    }
    fn tab_row(path: PathBuf) -> TabRow {
        TabRow {
            target: TabStripTabTarget::from_opaque_bytes(Vec::new()),
            identity: Uuid::nil(),
            path,
            group: Some("first".into()),
            label: "file.md".into(),
            active: true,
            dirty: true,
            pinned: true,
            virtual_path: true,
        }
    }
    fn group_row() -> GroupRow {
        GroupRow {
            target: TabStripGroupTarget::from_opaque_bytes(Vec::new()),
            id: "first".into(),
            name: "First".into(),
            collapsed: true,
            color_hex: "#abcdef".into(),
            rename_offered: true,
            inline_rename_requested: true,
            members: vec![0],
            member_paths: vec!["file.md".into()],
        }
    }
    fn catalog(path: PathBuf) -> TabCatalog {
        TabCatalog {
            tabs: vec![tab_row(path)],
            groups: vec![group_row()],
            order: vec![RootRow::Group(0)],
            correlation: TabStripCorrelation::from_opaque_bytes(Vec::new()),
            colors: Vec::new(),
            document_count: 1,
            restore_offered: true,
            drag_offered: false,
        }
    }
    fn expected_key(path: PathBuf) -> CatalogSemanticKey {
        CatalogSemanticKey {
            tabs: vec![TabSemanticKey {
                identity: Uuid::nil(),
                path,
                group: Some("first".into()),
                label: "file.md".into(),
                active: true,
                dirty: true,
                pinned: true,
                virtual_path: true,
            }],
            groups: vec![GroupSemanticKey {
                id: "first".into(),
                name: "First".into(),
                collapsed: true,
                color_hex: "#abcdef".into(),
                rename_offered: true,
                members: vec![0],
                member_paths: vec!["file.md".into()],
            }],
            root_order: vec![RootOrderKey::Group(0)],
            document_count: 1,
            restore_offered: true,
            drag_offered: false,
        }
    }
    #[test]
    fn rename_group_updates_only_the_matching_group_name() {
        let mut key = CatalogSemanticKey {
            tabs: Vec::new(),
            groups: vec![
                group("first", "First", false),
                group("second", "Second", true),
            ],
            root_order: vec![RootOrderKey::Group(0)],
            document_count: 1,
            restore_offered: false,
            drag_offered: false,
        };
        let unchanged = key.groups[1].clone();

        assert!(key.rename_group("first", "Renamed"));
        assert_eq!(key.groups[0].name, "Renamed");
        assert_eq!(key.groups[1], unchanged);
        assert!(!key.rename_group("missing", "Ignored"));
        assert_eq!(key.groups[0].name, "Renamed");
    }
    #[cfg(unix)]
    #[test]
    fn path_equality_preserves_non_utf8_bytes() {
        use std::os::unix::ffi::OsStringExt;

        let path = PathBuf::from(std::ffi::OsString::from_vec(vec![b'a', 0xff]));
        let key = catalog(path.clone()).semantic_key();

        assert_eq!(key, expected_key(path));
    }
}
