use super::reviewed_source::{RoutePin, SourcePin};
use crate::source_closure::structured_leaf_candidates::{
    StructuredLeafCandidate, StructuredLeafCandidatesReport,
};

const REQUIREMENT: &str = "document.tab-operation-family";
const MENU: &str = "crates/katana-ui/src/views/top_bar/tab_bar/tab_context_menu.rs";
pub(in crate::source_closure) const TRAILING_CLOSE: &str =
    "crates/katana-ui/src/views/top_bar/tab_bar/mod.rs";
const PRIMARY: &str = "crates/katana-ui/src/app/action/dispatch.rs";
const SECONDARY: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const DOCUMENT: &str = "crates/katana-ui/src/app/action/process_document.rs";
const TABS: &str = "crates/katana-ui/src/app/action/process_tabs.rs";
const CLOSE: &str = "crates/katana-ui/src/app/doc_close.rs";

const SOURCES: &[SourcePin] = &[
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

const ROUTES: &[RoutePin] = &[
    menu("CloseDocument", (43, 46), 44, PRIMARY, 48),
    menu("CloseOtherDocuments", (47, 50), 48, SECONDARY, 29),
    menu("CloseAllDocuments", (51, 54), 52, SECONDARY, 30),
    menu("CloseDocumentsToRight", (55, 58), 56, SECONDARY, 31),
    menu("CloseDocumentsToLeft", (59, 62), 60, SECONDARY, 32),
    menu("TogglePinDocument", (76, 79), 77, SECONDARY, 33),
    menu("RestoreClosedDocument", (30, 33), 31, SECONDARY, 34),
    RoutePin {
        requirement: REQUIREMENT,
        action: "CloseDocument",
        binding_path: TRAILING_CLOSE,
        branch_lines: (107, 109),
        construction_lines: (108, 108),
        dispatch_path: PRIMARY,
        dispatch_lines: (48, 48),
    },
];

const fn menu(
    action: &'static str,
    branch_lines: (usize, usize),
    construction: usize,
    dispatch_path: &'static str,
    dispatch: usize,
) -> RoutePin {
    RoutePin {
        requirement: REQUIREMENT,
        action,
        binding_path: MENU,
        branch_lines,
        construction_lines: (construction, construction),
        dispatch_path,
        dispatch_lines: (dispatch, dispatch),
    }
}

pub(in crate::source_closure) fn reviewed_tab_menu_candidates<'a>(
    report: &'a StructuredLeafCandidatesReport,
    sources: &[(&str, &str, &str)],
) -> Result<Vec<&'a StructuredLeafCandidate>, String> {
    super::reviewed_source::verify_available_sources(SOURCES, sources)?;
    ROUTES.iter().map(|route| route.candidate(report)).collect()
}
