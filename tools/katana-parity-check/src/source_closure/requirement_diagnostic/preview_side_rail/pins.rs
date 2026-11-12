use super::super::reviewed_source::SourcePin;
use super::{DISPATCH, RAIL, REFRESH, SECONDARY, TERTIARY, TOC};

/* WHY: 同じサイドバーに複数の操作があり、各ボタンから対応する状態更新までを照合する。 */
pub(super) const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: RAIL,
        sha256: "sha256:beb505ee951fc7ec2c28e0a5f66f2390aeec67b3b0e3618313a64c5a424a1e6f",
        lines: &[
            (
                45,
                "let toc_visible = self.app.state.config.settings.settings().layout.toc_visible;",
            ),
            (46, "if toc_visible {"),
            (54, "self.toc_btn_rect = Some(resp_toc.rect);"),
            (55, "if resp_toc.clicked() {"),
            (56, "self.app.pending_action = AppAction::ToggleToc;"),
            (
                60,
                "d.insert_temp(egui::Id::new(\"toc_hover_cooldown\"), true);",
            ),
            (72, "if resp_refresh.clicked() {"),
            (
                73,
                "self.app.pending_action = AppAction::RefreshDocument { is_manual: true };",
            ),
            (84, "if resp_search.clicked() {"),
            (85, "self.app.pending_action = AppAction::ToggleDocSearch;"),
            (96, "if resp_export.clicked() {"),
            (
                97,
                "self.app.pending_action = AppAction::ToggleExportPanel;",
            ),
            (108, "if resp_story.clicked() {"),
            (
                109,
                "self.app.pending_action = AppAction::ToggleStoryPanel;",
            ),
            (120, "if resp_tools.clicked() {"),
            (
                121,
                "self.app.pending_action = AppAction::ToggleToolsPanel;",
            ),
            (132, "if resp_info.clicked()"),
            (133, "&& let Some(doc) = self.app.state.active_document()"),
            (
                135,
                "self.app.pending_action = AppAction::ShowMetaInfo(doc.path.clone());",
            ),
        ],
    },
    SourcePin {
        path: DISPATCH,
        sha256: "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc",
        lines: &[
            (79, "AppAction::RefreshDocument { is_manual } => {"),
            (80, "self.handle_action_refresh_document(ctx, is_manual)"),
            (
                84,
                "AppAction::ToggleExportPanel => self.handle_toggle_panel(\"export\"),",
            ),
            (
                85,
                "AppAction::ToggleStoryPanel => self.handle_toggle_panel(\"story\"),",
            ),
            (
                86,
                "AppAction::ToggleToolsPanel => self.handle_toggle_panel(\"tools\"),",
            ),
            (
                88,
                "AppAction::ToggleToc => self.handle_toggle_panel(\"toc\"),",
            ),
            (154, "let open = match p {"),
            (161, "if !open {"),
            (162, "self.state.layout.show_export_panel = false;"),
            (163, "self.state.layout.show_story_panel = false;"),
            (164, "self.state.layout.show_tools_panel = false;"),
            (165, "self.state.layout.show_toc = false;"),
            (
                168,
                "\"export\" => self.state.layout.show_export_panel ^= true,",
            ),
            (
                169,
                "\"story\" => self.state.layout.show_story_panel ^= true,",
            ),
            (
                170,
                "\"tools\" => self.state.layout.show_tools_panel ^= true,",
            ),
            (171, "\"toc\" => self.state.layout.show_toc ^= true,"),
        ],
    },
    SourcePin {
        path: SECONDARY,
        sha256: "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315",
        lines: &[
            (89, "AppAction::ToggleDocSearch => {"),
            (90, "if !self.state.search.doc_search_open {"),
            (91, "self.state.search.doc_search_open = true;"),
            (
                94,
                ".insert_temp(egui::Id::new(\"search_newly_opened\"), true)",
            ),
            (96, "self.trigger_action(AppAction::DocSearchQueryChanged);"),
            (98, "self.state.search.doc_search_open = false;"),
            (99, "self.state.search.doc_search_matches.clear();"),
        ],
    },
    SourcePin {
        path: TERTIARY,
        sha256: "sha256:115375ae436daeb437d16e6847c70c5b229284a5c1f6f684c36e6c744573d2ea",
        lines: &[(
            21,
            "AppAction::ShowMetaInfo(path) => self.show_meta_info_for = Some(path),",
        )],
    },
    SourcePin {
        path: REFRESH,
        sha256: "sha256:98c5200a0364f80f55df0b9300838a440c9adf1a756dbb3d092fb14d18117a7d",
        lines: &[
            (
                108,
                "pub(super) fn handle_action_refresh_document(&mut self, ctx: &egui::Context, is_manual: bool) {",
            ),
            (
                109,
                "let Some(idx) = self.state.document.active_doc_idx else {",
            ),
            (
                112,
                "let path = self.state.document.open_documents[idx].path.clone();",
            ),
            (148, "if is_manual {"),
            (162, "self.full_refresh_preview(&path, \"\", is_manual, 1);"),
            (
                167,
                "self.apply_refreshed_content(ctx, idx, &path, new_content, is_manual)",
            ),
        ],
    },
    SourcePin {
        path: TOC,
        sha256: "sha256:708f1de82e731c529386ec7cec328d91d2204b6e359eb2758fd1d08762891023",
        lines: &[
            (15, "egui::Id::new(\"toc_hover_cooldown\")"),
            (
                20,
                "let toc_visible = self.app.state.config.settings.settings().layout.toc_visible;",
            ),
            (21, "if !toc_visible {"),
            (22, "return;"),
            (30, "if show_toc {"),
            (32, "self.render_toc_as_panel(ui, doc_path.as_deref());"),
            (
                43,
                "let in_cooldown: bool = ctx.data(|d| d.get_temp(toc_cooldown_id()).unwrap_or(false));",
            ),
            (45, "if in_cooldown && !over_btn {"),
            (
                46,
                "ctx.data_mut(|d| d.insert_temp(toc_cooldown_id(), false));",
            ),
            (
                48,
                "let should_open = over_btn && !in_cooldown && !current_open;",
            ),
            (50, "ctx.data_mut(|d| d.insert_temp(toc_hover_id(), true));"),
            (53, "if !toc_hover_open {"),
            (54, "return;"),
            (128, "if over_overlay || over_toc_btn {"),
            (
                132,
                "if !keep_open && ui.input(|i| i.pointer.hover_pos().is_some()) {",
            ),
            (
                133,
                "ui.ctx().data_mut(|d| d.insert_temp(toc_hover_id(), false));",
            ),
        ],
    },
];
