use serde::Serialize;

use super::eligibility::Eligibility;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum FileCommandKey {
    OpenWorkspace,
    OpenFileCurrent,
    CloseWorkspace,
    Save,
    CloseDocument,
    RestoreClosed,
}

pub(super) struct Specification {
    pub(super) key: FileCommandKey,
    pub(super) id: &'static str,
    pub(super) action: &'static str,
    pub(super) label: &'static str,
    pub(super) eligibility: Eligibility,
    pub(super) shortcut: Option<&'static str>,
}

pub(super) const COMMAND_COUNT: usize = 6;
pub(super) const FIELD_COUNT: usize = 7;
pub(super) const FILE_INVENTORY_OFFSET: usize = 1;
pub(super) const SPECIFICATIONS: [Specification; COMMAND_COUNT] = [
    Specification {
        key: FileCommandKey::OpenWorkspace,
        id: "file.open_workspace",
        action: "PickOpenWorkspace",
        label: "menu.open_workspace",
        eligibility: Eligibility::Always,
        shortcut: Some("primary+O"),
    },
    Specification {
        key: FileCommandKey::OpenFileCurrent,
        id: "file.open_file_current_workspace",
        action: "PickOpenFileInCurrentWorkspace",
        label: "action.open_file",
        eligibility: Eligibility::Always,
        shortcut: None,
    },
    Specification {
        key: FileCommandKey::CloseWorkspace,
        id: "file.close_workspace",
        action: "CloseWorkspace",
        label: "menu.close_workspace",
        eligibility: Eligibility::WorkspacePresent,
        shortcut: Some("primary+Shift+W"),
    },
    Specification {
        key: FileCommandKey::Save,
        id: "file.save",
        action: "SaveDocument",
        label: "menu.save",
        eligibility: Eligibility::ActiveDocumentPresent,
        shortcut: Some("primary+S"),
    },
    Specification {
        key: FileCommandKey::CloseDocument,
        id: "file.close_document",
        action: "CloseActiveDocument",
        label: "menu.close_document",
        eligibility: Eligibility::ActiveDocumentPresent,
        shortcut: Some("primary+W"),
    },
    Specification {
        key: FileCommandKey::RestoreClosed,
        id: "file.restore_closed",
        action: "RestoreClosedDocument",
        label: "menu.restore_closed",
        eligibility: Eligibility::RecentlyClosedNonempty,
        shortcut: Some("primary+Shift+T"),
    },
];

impl Specification {
    pub(super) fn fields(&self) -> Vec<(&'static str, String)> {
        let shortcut = self
            .shortcut
            .map_or_else(|| "&[]".into(), |value| format!("&[{value:?}]"));
        vec![
            ("id", format!("{:?}", self.id)),
            ("action", format!("AppAction::{}", self.action)),
            ("group", "CommandGroup::File".into()),
            ("context", "ShortcutContext::Global".into()),
            ("label", format!("|| I18nOps::get().{}.clone()", self.label)),
            ("is_available", self.eligibility.expression().into()),
            ("default_shortcuts", shortcut),
        ]
    }
}
