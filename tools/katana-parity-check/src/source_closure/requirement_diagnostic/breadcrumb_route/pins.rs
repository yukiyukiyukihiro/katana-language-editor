use super::super::reviewed_source::SourcePin;

pub(super) const TOOLBAR: &str = "crates/katana-ui/src/views/app_frame/tab_toolbar.rs";
pub(super) const BREADCRUMB: &str = "crates/katana-ui/src/views/app_frame/breadcrumbs.rs";
pub(super) const MENU: &str = "crates/katana-ui/src/views/panels/explorer/breadcrumb.rs";
pub(super) const TREE: &str = "crates/katana-ui/src/views/panels/tree/logic.rs";
pub(super) const RELATIVE: &str = "crates/katana-ui/src/shell_logic/logic.rs";
pub(super) const POPUP: &str = "crates/katana-ui/src/widgets/menu_button/mod.rs";
pub(super) const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch.rs";
pub(super) const HANDLER: &str = "crates/katana-ui/src/app/action/process_document.rs";
pub(super) const DOCUMENT: &str = "crates/katana-ui/src/app/document.rs";

pub(super) const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: TOOLBAR,
        sha256: "sha256:a52fbd3655693a834fd61ee8a6271a3fef21319f873d71d6f9e34598cf9c8f35",
        lines: &[
            (50, "let is_virtual = p.starts_with(\"Katana://ChangeLog\")"),
            (
                53,
                "|| crate::app::LintFixReviewPath::is_review_path(&doc.path);",
            ),
            (86, "if is_virtual {"),
            (91, "out_action = Some(a);"),
            (108, "app.pending_action = a;"),
            (
                119,
                "Breadcrumbs::new(app, &rel, ws_root.as_deref()).show(ui)",
            ),
        ],
    },
    SourcePin {
        path: BREADCRUMB,
        sha256: "sha256:e66ddf35029b6ded5f54aa372f4ce2495164ca29a4e4c279b7212048e35749d0",
        lines: &[
            (
                27,
                "if rel.starts_with(\"Katana://Demo/\") || rel.starts_with(\"Katana://LinterDocs/\") {",
            ),
            (
                29,
                "if let Some(name) = rel.split('/').rfind(|s| !s.is_empty()) {",
            ),
            (50, "if ws_root.is_none() {"),
            (55, "current_path = current_path.join(seg);"),
            (58, "if is_last {"),
            (
                85,
                "crate::widgets::MenuButtonOps::show_unframed(ui, egui::RichText::new(seg).small(), |ui| {",
            ),
            (88, "if let Some(ws) = &app.state.workspace.data"),
            (
                95,
                "crate::views::panels::explorer::BreadcrumbMenu::new(children, &mut ctx_action)",
            ),
            (
                99,
                "if !matches!(ctx_action, crate::app_state::AppAction::None) {",
            ),
            (101, "ui.close();"),
            (109, "rel.split(['/', '\\\\'])"),
        ],
    },
    SourcePin {
        path: MENU,
        sha256: "sha256:dae89c84050d5413430c5b6ff237444fc8aaacde82f3e1f4abb9e3d5a24ff1ca",
        lines: &[
            (
                21,
                "katana_core::workspace::TreeEntry::Directory { path, children } => {",
            ),
            (23, "crate::widgets::MenuButtonOps::show(ui, name, |ui| {"),
            (27, "katana_core::workspace::TreeEntry::File { path } => {"),
            (29, "if ui.button(name).clicked() {"),
        ],
    },
    SourcePin {
        path: TREE,
        sha256: "sha256:06392708e613be3fec2df30806197cb3aab2cf1f6da35d1287f247493b786c5b",
        lines: &[
            (57, "pub fn find_node_in_tree<'a>("),
            (67, "if target.starts_with(path)"),
            (
                68,
                "&& let Some(found) = Self::find_node_in_tree(children, target)",
            ),
        ],
    },
    SourcePin {
        path: RELATIVE,
        sha256: "sha256:74576af53b275983fdc11dccc4ce06579184839f3c40810a91c0335fa27f3115",
        lines: &[
            (
                17,
                "pub fn relative_full_path(path: &Path, ws_root: Option<&Path>) -> String {",
            ),
            (19, "Some(root) => path.strip_prefix(root).unwrap_or(path),"),
            (22, "rel.display().to_string()"),
        ],
    },
    SourcePin {
        path: POPUP,
        sha256: "sha256:75f19323cdebd0ec90ba610d9d99e161df72b334b09e0b36045278707e3aedc7",
        lines: &[
            (16, "ui.menu_button(label, add_contents)"),
            (
                26,
                "egui::containers::menu::MenuButton::from_button(button).ui(ui, add_contents);",
            ),
        ],
    },
    SourcePin {
        path: DISPATCH,
        sha256: "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc",
        lines: &[(
            35,
            "AppAction::SelectDocument(p) => self.handle_action_select_document(p),",
        )],
    },
    SourcePin {
        path: HANDLER,
        sha256: "sha256:db321433bc6083cf1040223c88fccf2d9b0460e1b522189ca3418bf5266ea408",
        lines: &[
            (
                148,
                "pub(super) fn handle_action_select_document(&mut self, p: std::path::PathBuf) {",
            ),
            (149, "self.handle_select_document(p, true);"),
            (151, "self.state.layout.show_search_modal = false;"),
        ],
    },
    SourcePin {
        path: DOCUMENT,
        sha256: "sha256:8893a8dec351261e5663e331b084808afe42c207f5d389326bba0e0022b8043f",
        lines: &[
            (44, "self.state.document.active_doc_idx = Some(idx);"),
            (
                62,
                "self.full_refresh_preview(&path, &src, false, concurrency);",
            ),
            (68, "self.refresh_doc_search_matches(&src);"),
            (
                70,
                "self.pending_action = crate::app_state::AppAction::RefreshDiagnostics;",
            ),
            (
                76,
                "match ImageDocumentOps::load_or_create(&self.fs, &path) {",
            ),
            (
                101,
                "self.full_refresh_preview(&path, &src, false, concurrency);",
            ),
            (
                104,
                "self.state.document.active_doc_idx = Some(self.state.document.open_documents.len() - 1);",
            ),
            (118, "self.save_workspace_state();"),
            (
                119,
                "self.pending_action = crate::app_state::AppAction::RefreshDiagnostics;",
            ),
        ],
    },
];
