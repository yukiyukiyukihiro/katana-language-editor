use super::super::reviewed_source::{RoutePin, SourcePin};
use super::{PopupPin, REQUIREMENT};

const POPUP: &str = "crates/katana-ui/src/views/top_bar/tab_bar/group_header_popup.rs";
const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_tertiary.rs";
const ATTRIBUTE_HANDLER: &str = "crates/katana-ui/src/app/action/process_groups.rs";
const LIFECYCLE_HANDLER: &str = "crates/katana-ui/src/app/action/process_group_lifecycle.rs";

pub(super) const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: POPUP,
        sha256: "sha256:e2f3bcf5e12302cd8966300507be333b065bcf96a70c1ec78973510a0d76916f",
        lines: &[
            (40, "egui::TextEdit::singleline(new_name)"),
            (91, "if new_name != self.g.name {"),
            (92, "*self.tab_action = Some(AppAction::RenameTabGroup {"),
            (97, "if new_color != self.g.color_hex {"),
            (98, "*self.tab_action = Some(AppAction::RecolorTabGroup {"),
            (104, "if ui.button(&i18n.tab.ungroup).clicked() {"),
            (
                105,
                "*self.tab_action = Some(AppAction::UngroupTabGroup(self.g.id.clone()));",
            ),
            (108, "if ui.button(&i18n.tab.close_group).clicked() {"),
            (
                109,
                "*self.tab_action = Some(AppAction::CloseTabGroup(self.g.id.clone()));",
            ),
        ],
    },
    SourcePin {
        path: DISPATCH,
        sha256: "sha256:115375ae436daeb437d16e6847c70c5b229284a5c1f6f684c36e6c744573d2ea",
        lines: &[
            (
                97,
                "self.handle_action_rename_tab_group(group_id, new_name)",
            ),
            (
                103,
                "} => self.handle_action_recolor_tab_group(group_id, new_color),",
            ),
            (
                104,
                "AppAction::CloseTabGroup(group_id) => self.handle_action_close_tab_group(group_id),",
            ),
            (105, "AppAction::UngroupTabGroup(group_id) => {"),
            (
                106,
                "self.state.document.tab_groups.retain(|g| g.id != group_id);",
            ),
            (107, "self.save_workspace_state();"),
        ],
    },
    SourcePin {
        path: ATTRIBUTE_HANDLER,
        sha256: "sha256:d8203413de34d7fbfd64b9c0dd0b631c91e1baab4c5aee32c6213b84592ff8a2",
        lines: &[
            (131, "g.name = new_name;"),
            (133, "self.save_workspace_state();"),
            (144, "g.color_hex = new_color;"),
            (146, "self.save_workspace_state();"),
        ],
    },
    SourcePin {
        path: LIFECYCLE_HANDLER,
        sha256: "sha256:03f8fa29c1d02a4aa401258bbdf671517e06646e780e9ec12af20f2afc5ce619",
        lines: &[
            (
                21,
                "self.state.push_recently_closed(doc.path, doc.is_pinned);",
            ),
            (26, "self.state.document.open_documents = keep;"),
            (36, "new_idx.or(Some(docs_len - 1))"),
            (
                48,
                "self.state.document.tab_groups.retain(|g| g.id != group_id);",
            ),
            (49, "self.save_workspace_state();"),
        ],
    },
];

pub(super) const ACTIONS: &[PopupPin] = &[
    PopupPin {
        route: RoutePin {
            requirement: REQUIREMENT,
            action: "RenameTabGroup",
            binding_path: POPUP,
            branch_lines: (91, 96),
            construction_lines: (92, 95),
            dispatch_path: DISPATCH,
            dispatch_lines: (96, 98),
        },
        handler_path: ATTRIBUTE_HANDLER,
        group_field: "name",
        state_assignment: 131,
        save_call: 133,
    },
    PopupPin {
        route: RoutePin {
            requirement: REQUIREMENT,
            action: "RecolorTabGroup",
            binding_path: POPUP,
            branch_lines: (97, 102),
            construction_lines: (98, 101),
            dispatch_path: DISPATCH,
            dispatch_lines: (100, 103),
        },
        handler_path: ATTRIBUTE_HANDLER,
        group_field: "color_hex",
        state_assignment: 144,
        save_call: 146,
    },
    PopupPin {
        route: RoutePin {
            requirement: REQUIREMENT,
            action: "CloseTabGroup",
            binding_path: POPUP,
            branch_lines: (108, 111),
            construction_lines: (109, 109),
            dispatch_path: DISPATCH,
            dispatch_lines: (104, 104),
        },
        handler_path: LIFECYCLE_HANDLER,
        group_field: "members",
        state_assignment: 26,
        save_call: 49,
    },
    PopupPin {
        route: RoutePin {
            requirement: REQUIREMENT,
            action: "UngroupTabGroup",
            binding_path: POPUP,
            branch_lines: (104, 107),
            construction_lines: (105, 105),
            dispatch_path: DISPATCH,
            dispatch_lines: (105, 108),
        },
        handler_path: DISPATCH,
        group_field: "tab_groups",
        state_assignment: 106,
        save_call: 107,
    },
];
