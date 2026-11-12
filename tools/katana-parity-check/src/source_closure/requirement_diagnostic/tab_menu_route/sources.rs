use super::super::reviewed_source::SourcePin;

pub(super) const MENU: &str = "crates/katana-ui/src/views/top_bar/tab_bar/tab_context_menu.rs";
pub(in crate::source_closure) const TRAILING_CLOSE: &str =
    "crates/katana-ui/src/views/top_bar/tab_bar/mod.rs";
pub(in crate::source_closure) const TRAILING_UNPIN: &str =
    "crates/katana-ui/src/views/top_bar/tab_bar/tab_item/mod.rs";
pub(super) const PRIMARY: &str = "crates/katana-ui/src/app/action/dispatch.rs";
pub(super) const SECONDARY: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
pub(super) const TERTIARY: &str = "crates/katana-ui/src/app/action/dispatch_tertiary.rs";
const GROUPS: &str = "crates/katana-ui/src/app/action/process_groups.rs";
const DOCUMENT: &str = "crates/katana-ui/src/app/action/process_document.rs";
const TABS: &str = "crates/katana-ui/src/app/action/process_tabs.rs";
const CLOSE: &str = "crates/katana-ui/src/app/doc_close.rs";

pub(super) const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: MENU,
        sha256: "sha256:dfe1c73296a17b268a952b7ad8a92bf43026e27e64f9caaa50ddb992d60c92cc",
        lines: &[
            (28, "if !is_virtual && !self.recently_closed_tabs_empty {"),
            (30, "if ui.button(&i18n.tab.restore_closed).clicked() {"),
            (31, "*tab_action = Some(AppAction::RestoreClosedDocument);"),
            (
                44,
                "*tab_action = Some(AppAction::CloseDocument(self.idx));",
            ),
            (
                48,
                "*tab_action = Some(AppAction::CloseOtherDocuments(self.idx));",
            ),
            (52, "*tab_action = Some(AppAction::CloseAllDocuments);"),
            (
                56,
                "*tab_action = Some(AppAction::CloseDocumentsToRight(self.idx));",
            ),
            (
                60,
                "*tab_action = Some(AppAction::CloseDocumentsToLeft(self.idx));",
            ),
            (
                77,
                "*tab_action = Some(AppAction::TogglePinDocument(self.idx));",
            ),
            (143, "if ui.button(&i18n.tab.remove_from_group).clicked() {"),
            (
                144,
                "*tab_action = Some(AppAction::RemoveTabFromGroup(self.doc.path.clone()));",
            ),
        ],
    },
    SourcePin {
        path: TRAILING_CLOSE,
        sha256: "sha256:cf244cf50ae0144bf5e245b7856cb1e3cafe7c9b39c198c7b74c58c11bc3c6ae",
        lines: &[
            (107, "if let Some(idx) = close_idx {"),
            (108, "tab_action = Some(AppAction::CloseDocument(idx));"),
        ],
    },
    SourcePin {
        path: TRAILING_UNPIN,
        sha256: "sha256:05a53219940337651d5c337210fe05ecc8fc17b6114996292db27871e5df3c83",
        lines: &[
            (80, "&& c.clicked()"),
            (82, "if self.doc.is_pinned {"),
            (
                83,
                "*tab_action = Some(AppAction::TogglePinDocument(self.idx));",
            ),
        ],
    },
    SourcePin {
        path: PRIMARY,
        sha256: "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc",
        lines: &[(
            48,
            "AppAction::CloseDocument(idx) => self.handle_action_close_document(idx),",
        )],
    },
    SourcePin {
        path: SECONDARY,
        sha256: "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315",
        lines: &[
            (
                29,
                "AppAction::CloseOtherDocuments(idx) => self.handle_action_close_other_documents(idx),",
            ),
            (
                30,
                "AppAction::CloseAllDocuments => self.handle_action_close_all_documents(),",
            ),
            (
                31,
                "AppAction::CloseDocumentsToRight(idx) => self.handle_action_close_to_right(idx),",
            ),
            (
                32,
                "AppAction::CloseDocumentsToLeft(idx) => self.handle_action_close_to_left(idx),",
            ),
            (
                33,
                "AppAction::TogglePinDocument(idx) => self.handle_action_toggle_pin(idx),",
            ),
            (
                34,
                "AppAction::RestoreClosedDocument => self.handle_action_restore_closed_document(),",
            ),
        ],
    },
    SourcePin {
        path: TERTIARY,
        sha256: "sha256:115375ae436daeb437d16e6847c70c5b229284a5c1f6f684c36e6c744573d2ea",
        lines: &[
            (93, "AppAction::RemoveTabFromGroup(member) => {"),
            (94, "self.handle_action_remove_tab_from_group(member)"),
        ],
    },
    SourcePin {
        path: GROUPS,
        sha256: "sha256:d8203413de34d7fbfd64b9c0dd0b631c91e1baab4c5aee32c6213b84592ff8a2",
        lines: &[
            (114, "g.members.retain(|m| m != &member_str);"),
            (119, ".retain(|g| !g.members.is_empty());"),
            (120, "self.save_workspace_state();"),
        ],
    },
    SourcePin {
        path: DOCUMENT,
        sha256: "sha256:db321433bc6083cf1040223c88fccf2d9b0460e1b522189ca3418bf5266ea408",
        lines: &[
            (190, "&& self.state.document.open_documents[idx].is_pinned"),
            (195, "self.state.layout.pending_close_confirm = Some(idx);"),
            (197, "self.force_close_document(idx);"),
        ],
    },
    SourcePin {
        path: TABS,
        sha256: "sha256:91cd1cdc2936b85cf045d8d7740010211a1a8c43fd101bde698ff14a868d82ff",
        lines: &[
            (18, "} else if doc.is_pinned {"),
            (29, "self.save_workspace_state();"),
            (36, "if doc.is_pinned {"),
            (49, "self.save_workspace_state();"),
            (58, "if i <= idx || doc.is_pinned {"),
            (77, "self.save_workspace_state();"),
            (86, "if i >= idx || doc.is_pinned {"),
            (103, "self.save_workspace_state();"),
            (112, "doc.is_pinned = is_now_pinned;"),
            (117, "g.members.retain(|m| m != &doc_str);"),
            (135, "self.save_workspace_state();"),
            (
                139,
                "let Some((path, is_pinned)) = self.state.document.recently_closed_tabs.pop_back() else {",
            ),
            (142, "self.handle_select_document(path.clone(), true);"),
            (150, "doc.is_pinned = is_pinned;"),
            (167, "self.save_workspace_state();"),
        ],
    },
    SourcePin {
        path: CLOSE,
        sha256: "sha256:c1723c2fdb336b0f0f96752c3dbc1f5f374766f272672db7e94927443f570738",
        lines: &[
            (
                11,
                "let closed_doc = self.state.document.open_documents.remove(idx);",
            ),
            (
                21,
                ".push_recently_closed(closed_doc.path.clone(), closed_doc.is_pinned);",
            ),
            (
                37,
                ".saturating_sub(if self.state.document.active_doc_idx == Some(idx) {",
            ),
            (46, "self.save_workspace_state();"),
            (47, "self.cleanup_closed_tab_previews();"),
        ],
    },
];
