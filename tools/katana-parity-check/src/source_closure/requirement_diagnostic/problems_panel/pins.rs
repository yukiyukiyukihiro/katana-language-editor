use super::super::reviewed_source::SourcePin;

pub(super) const FRAME: &str = "crates/katana-ui/src/views/app_frame/ui.rs";
pub(super) const STATUS: &str = "crates/katana-ui/src/views/top_bar/status_bar.rs";
pub(super) const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
pub(super) const PANEL: &str = "crates/katana-ui/src/views/panels/problems/ui.rs";
pub(super) const SCOPE: &str = "crates/katana-ui/src/views/panels/problems/scope.rs";
pub(super) const STATE: &str = "crates/katana-ui/src/app_state.rs";
pub(super) const DIAGNOSTICS: &str = "crates/katana-ui/src/state/diagnostics.rs";
const DIAGNOSTICS_SHA: &str =
    "sha256:44fd19eb73ccf2bcf9f25dfc0ff608051cd7c7f0479119f746868ced025af0bb";
pub(super) const RENDERER: &str =
    "crates/katana-ui/src/views/panels/problems/diagnostics_renderer.rs";

pub(super) const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: FRAME,
        sha256: "sha256:1be493e979d2910485bcbd27aedec6949f451500a1be8b81100555adfe9a8be1",
        lines: &[
            (
                33,
                "let total_problems = app.state.status_bar_problem_count();",
            ),
            (
                46,
                "crate::views::panels::problems::ProblemsPanel::new(&mut app.state, &mut app.pending_action)",
            ),
            (47, ".show(ui);"),
            (
                68,
                "crate::views::top_bar::StatusBar::new(resolved_status, is_dirty, export_filenames)",
            ),
            (69, ".show(ui, total_problems);"),
            (71, "if let Some(a) = action {"),
            (72, "out_action = Some(a);"),
        ],
    },
    SourcePin {
        path: STATUS,
        sha256: "sha256:0d6b6328533cd82a41b9370b2b407dd063ad78d3b6a48e82177f1c3472ba2496",
        lines: &[
            (88, ".clicked()"),
            (90, "action = Some(AppAction::ToggleProblemsPanel);"),
        ],
    },
    SourcePin {
        path: DISPATCH,
        sha256: "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315",
        lines: &[(
            105,
            "AppAction::ToggleProblemsPanel => self.state.diagnostics.is_panel_open ^= true,",
        )],
    },
    SourcePin {
        path: PANEL,
        sha256: "sha256:da28c11efb73b980bc6811084cfeef9795e37d1c0e7899d3cb8bc340fdca40c2",
        lines: &[
            (21, "if !self.state.diagnostics.is_panel_open {"),
            (25, "let response = egui::Panel::bottom(\"problems_panel\")"),
            (
                38,
                "crate::Icon::ExpandAll.button(ui, crate::icon::IconSize::Small),",
            ),
            (40, ".clicked()"),
            (42, "expand_action = Some(true);"),
            (46, "crate::Icon::CollapseAll"),
            (49, ".clicked()"),
            (51, "expand_action = Some(false);"),
            (54, "if expand_action.is_some() {"),
            (55, "self.state.diagnostics.expand_all = expand_action;"),
            (
                67,
                "super::scope::ProblemScopeOps::render_toggle(ui, self.state);",
            ),
            (76, ".problems_panel_close"),
            (79, ".clicked()"),
            (81, "self.state.diagnostics.is_panel_open = false;"),
            (
                114,
                "let visible_paths = super::scope::ProblemScopeOps::visible_paths(self.state);",
            ),
            (
                115,
                "let total = self.state.diagnostics.total_problems_for_paths(&visible_paths);",
            ),
            (116, "if total == 0 {"),
            (
                119,
                "crate::i18n::I18nOps::get().status.no_problems_found.clone(),",
            ),
            (124, "let expand_all = self.state.diagnostics.expand_all;"),
            (125, "for path in visible_paths {"),
            (
                144,
                "super::diagnostics_renderer::DiagnosticsRendererOps::show_file_diagnostics(ui, &path, diagnostics, expand_all, content)",
            ),
            (150, "self.state.diagnostics.expand_all = None;"),
        ],
    },
    SourcePin {
        path: SCOPE,
        sha256: "sha256:bc138b52ebc38d50ffd14bc4bb9e390ca110732bdad92862c6fcb5a052428d93",
        lines: &[
            (
                15,
                "let choices = vec![open_tabs_label.as_str(), active_tab_label.as_str()];",
            ),
            (22, "\"problems-scope-toggle\","),
            (29, "if response.changed() {"),
            (
                30,
                "state.diagnostics.scope = Self::scope_from_label(&selected, &active_tab_label);",
            ),
            (35, "state.paths_for_problem_scope(state.diagnostics.scope)"),
            (50, "if selected == active_tab_label {"),
            (51, "ProblemsScope::ActiveTab"),
            (53, "ProblemsScope::OpenTabs"),
        ],
    },
    SourcePin {
        path: STATE,
        sha256: "sha256:73e4ac553005116cd83b8f68577c8afd285a9cbf62bc3271f38a471826784541",
        lines: &[
            (
                110,
                "pub fn paths_for_problem_scope(&self, scope: ProblemsScope) -> Vec<std::path::PathBuf> {",
            ),
            (112, "ProblemsScope::OpenTabs => self"),
            (114, ".open_documents"),
            (116, ".map(|doc| doc.path.clone())"),
            (118, "ProblemsScope::ActiveTab => self"),
            (119, ".active_document()"),
            (120, ".map(|doc| vec![doc.path.clone()])"),
            (121, ".unwrap_or_default(),"),
            (126, "let scope = if self.diagnostics.is_panel_open {"),
            (127, "self.diagnostics.scope"),
            (129, "ProblemsScope::OpenTabs"),
            (131, "let paths = self.paths_for_problem_scope(scope);"),
            (132, "self.diagnostics.total_problems_for_paths(&paths)"),
        ],
    },
    SourcePin {
        path: DIAGNOSTICS,
        sha256: DIAGNOSTICS_SHA,
        lines: &[
            (108, ".filter_map(|path| self.problems.get(path))"),
            (112, ".filter(|item| item.official_meta.is_some())"),
            (115, ".sum()"),
        ],
    },
    SourcePin {
        path: RENDERER,
        sha256: "sha256:d8dea7e8a969a49e1a2704504187f62212d7fde3d414861df3ef75bade9a41e3",
        lines: &[
            (25, "let id = ui.make_persistent_id(path);"),
            (
                27,
                "egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true);",
            ),
            (28, "if let Some(expand) = expand_all {"),
            (29, "state.set_open(expand);"),
            (36, ".show_header(ui, |ui| {"),
            (48, ".body(|ui| {"),
            (56, "for diag in active_diags {"),
            (
                57,
                "if let Some(act) = Self::show_diagnostic_row(ui, diag, path, content) {",
            ),
        ],
    },
];
