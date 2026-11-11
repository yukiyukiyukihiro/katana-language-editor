use serde::Serialize;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum EvidenceRole {
    RouteCandidate,
    DeclarationTestSupport,
    SharedHostTransport,
}

pub(super) struct EntrySpec {
    pub(super) requirement_id: &'static str,
    pub(super) short_reference: &'static str,
    pub(super) unresolved_source_path: &'static str,
    pub(super) source_path: &'static str,
    pub(super) reason: &'static str,
    pub(super) role: EvidenceRole,
    pub(super) symbol: &'static str,
    pub(super) marker: &'static str,
    pub(super) start: usize,
    pub(super) end: usize,
}

const REPLACE_DISPATCH: EntrySpec = EntrySpec {
    requirement_id: "replace.current",
    short_reference: "crates/katana-ui/src/app_action_types.rs",
    unresolved_source_path: "crates/katana-ui/src/app_action_types.rs",
    source_path: "crates/katana-ui/src/app/action/dispatch.rs",
    reason: "no branch found in source file",
    role: EvidenceRole::SharedHostTransport,
    symbol: "AppAction::ReplaceText dispatch arm",
    marker: "AppAction::ReplaceText { span, replacement }",
    start: 59,
    end: 61,
};

const REPLACE_EFFECT: EntrySpec = EntrySpec {
    source_path: "crates/katana-ui/src/app/document_edit.rs",
    symbol: "DocumentEditOps::handle_replace_text",
    marker: "updated.replace_range(span, &replacement)",
    start: 34,
    end: 40,
    ..REPLACE_DISPATCH
};

pub(super) const ENTRIES: &[EntrySpec] = &[
    EntrySpec {
        requirement_id: "document.tab-operation-family",
        short_reference: "crates/katana-ui/src/views/top_bar/tab_bar/**",
        unresolved_source_path: "crates/katana-ui/src/views/top_bar/tab_bar/tab_item/drag.rs",
        source_path: "crates/katana-ui/src/views/top_bar/tab_bar/tab_item/drag.rs",
        reason: "no branch found in source file",
        role: EvidenceRole::RouteCandidate,
        symbol: "TabItem::handle_drag",
        marker: "handle_drag",
        start: 9,
        end: 44,
    },
    EntrySpec {
        requirement_id: "document.tab-operation-family",
        short_reference: "crates/katana-ui/src/views/top_bar/tab_bar/**",
        unresolved_source_path: "crates/katana-ui/src/views/top_bar/tab_bar/tab_item_tests.rs",
        source_path: "crates/katana-ui/src/views/top_bar/tab_bar/tab_item_tests.rs",
        reason: "no branch found in source file",
        role: EvidenceRole::DeclarationTestSupport,
        symbol: "parent_tab_rect_ignores_close_response_height",
        marker: "parent_tab_rect_ignores_close_response_height",
        start: 38,
        end: 47,
    },
    EntrySpec {
        requirement_id: "preview.task-toggle-stale-or-missing",
        short_reference: "crates/katana-ui/src/app_action_types.rs",
        unresolved_source_path: "crates/katana-ui/src/app_action_types.rs",
        source_path: "crates/katana-ui/src/app_action_types.rs",
        reason: "no branch found in source file",
        role: EvidenceRole::DeclarationTestSupport,
        symbol: "AppAction::ToggleTaskList",
        marker: "ToggleTaskList",
        start: 51,
        end: 54,
    },
    EntrySpec {
        requirement_id: "replace.all",
        short_reference: "crates/katana-ui/src/app_action_types.rs",
        unresolved_source_path: "crates/katana-ui/src/app_action_types.rs",
        source_path: "crates/katana-ui/src/app_action_types.rs",
        reason: "no branch found in source file",
        role: EvidenceRole::DeclarationTestSupport,
        symbol: "AppAction::ReplaceText",
        marker: "ReplaceText",
        start: 41,
        end: 44,
    },
    EntrySpec {
        requirement_id: "replace.current",
        short_reference: "crates/katana-ui/src/app_action_types.rs",
        unresolved_source_path: "crates/katana-ui/src/app_action_types.rs",
        source_path: "crates/katana-ui/src/app_action_types.rs",
        reason: "no branch found in source file",
        role: EvidenceRole::DeclarationTestSupport,
        symbol: "AppAction::ReplaceText",
        marker: "ReplaceText",
        start: 41,
        end: 44,
    },
    REPLACE_DISPATCH,
    REPLACE_EFFECT,
    EntrySpec {
        requirement_id: "replace.all",
        ..REPLACE_DISPATCH
    },
    EntrySpec {
        requirement_id: "replace.all",
        ..REPLACE_EFFECT
    },
    EntrySpec {
        requirement_id: "shortcut.command-inventory-family",
        short_reference: "crates/katana-ui/src/state/command_inventory/file_commands.rs",
        unresolved_source_path: "crates/katana-ui/src/state/command_inventory/file_commands.rs",
        source_path: "crates/katana-ui/src/state/command_inventory/file_commands.rs",
        reason: "no branch found in source file",
        role: EvidenceRole::RouteCandidate,
        symbol: "FileCommands::get",
        marker: "pub fn get()",
        start: 8,
        end: 68,
    },
    EntrySpec {
        requirement_id: "view.layout-persistence",
        short_reference: "crates/katana-ui/tests/integration/editor/layout_persistence.rs",
        unresolved_source_path: "crates/katana-ui/tests/integration/editor/layout_persistence.rs",
        source_path: "crates/katana-ui/tests/integration/editor/layout_persistence.rs",
        reason: "no branch found in source file",
        role: EvidenceRole::DeclarationTestSupport,
        symbol: "test_split_direction_setting_toggles_correctly",
        marker: "test_split_direction_setting_toggles_correctly",
        start: 77,
        end: 119,
    },
    EntrySpec {
        requirement_id: "workspace-search.markdown-history-family",
        short_reference: "crates/katana-core/src/workspace/types.rs",
        unresolved_source_path: "crates/katana-core/src/workspace/types.rs",
        source_path: "crates/katana-core/src/workspace/types.rs",
        reason: "no branch found in source file",
        role: EvidenceRole::DeclarationTestSupport,
        symbol: "Workspace",
        marker: "pub struct Workspace",
        start: 15,
        end: 19,
    },
];
