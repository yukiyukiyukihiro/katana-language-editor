use super::super::super::reviewed_source::SourcePin;

pub(super) const PANEL: &str = "crates/katana-ui/src/views/panels/problems/ui.rs";
pub(super) const RENDERER: &str =
    "crates/katana-ui/src/views/panels/problems/diagnostics_renderer.rs";
pub(super) const BULK: &str = "crates/katana-ui/src/views/panels/problems/bulk_fixes.rs";
pub(super) const PREVIEW: &str =
    "crates/katana-ui/src/views/panels/problems/fix_preview_renderer.rs";
pub(super) const MODEL: &str = "crates/katana-ui/src/views/panels/problems/fix_preview_model.rs";

pub(super) const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: PANEL,
        sha256: "sha256:da28c11efb73b980bc6811084cfeef9795e37d1c0e7899d3cb8bc340fdca40c2",
        lines: &[
            (
                84,
                "super::scope::ProblemScopeOps::visible_paths(self.state);",
            ),
            (89, "&visible_paths,"),
            (91, "if !batches.is_empty()"),
            (102, "crate::app_state::AppAction::ApplyLintFixesForFiles("),
        ],
    },
    SourcePin {
        path: RENDERER,
        sha256: "sha256:d8dea7e8a969a49e1a2704504187f62212d7fde3d414861df3ef75bade9a41e3",
        lines: &[
            (17, ".filter(|d| d.official_meta.is_some())"),
            (
                34,
                "super::bulk_fixes::ProblemBulkFixOps::file_batch(path, diagnostics, content);",
            ),
            (41, ".clicked()"),
            (
                43,
                "action = Some(crate::app_state::AppAction::ApplyLintFixesForFiles(vec![",
            ),
            (
                137,
                "action = Some(crate::app_state::AppAction::SelectDocumentAndJump {",
            ),
            (139, "line: diag.range.start_line,"),
            (153, "if !meta.docs_url.is_empty() {"),
            (155, "if ui.link(docs_text).clicked() {"),
            (
                156,
                "action = Some(crate::app_state::AppAction::OpenLinterDoc(",
            ),
            (166, "{"),
            (168, ".button(&crate::i18n::I18nOps::get().linter.fix)"),
            (175, "if resp.clicked() {"),
            (
                176,
                "action = Some(crate::app_state::AppAction::ApplyLintFixesForFiles(vec![",
            ),
            (180, "source: content.map(str::to_string),"),
        ],
    },
    SourcePin {
        path: BULK,
        sha256: "sha256:4079c6c7cfcef7814625afc7cfacf6b94cec9a734e5ed5a1bdbd1e0dcc48346e",
        lines: &[
            (
                11,
                ".filter(|diagnostic| diagnostic.official_meta.is_some())",
            ),
            (12, ".filter_map(|diagnostic| diagnostic.fix_info.clone())"),
            (26, ".filter_map(|path| {"),
            (41, ") -> Option<crate::app_action::LintFixBatch> {"),
            (43, "if fixes.is_empty() {"),
            (46, "Some(crate::app_action::LintFixBatch {"),
            (57, "let fixes = Self::file_fixes(diagnostics);"),
            (59, "return fixes;"),
        ],
    },
    SourcePin {
        path: PREVIEW,
        sha256: "sha256:b3174d6d7fd073dc46256ee622da2cb7ac83f7c324859a4cf82f7ec3ef8ad1f4",
        lines: &[
            (27, "let Some(content) = content else {"),
            (31, ".fix_preview_missing_content,"),
            (
                36,
                "let Some(rows) = super::fix_preview_model::FixPreviewModelOps::build(fix, content) else {",
            ),
            (41, "Self::show_removed_lines(ui, &rows);"),
            (43, "Self::show_added_lines(ui, &rows);"),
            (
                74,
                "egui::RichText::new(&crate::i18n::I18nOps::get().linter.fix_preview_more).weak(),",
            ),
        ],
    },
    SourcePin {
        path: MODEL,
        sha256: "sha256:46bffe856e99e7487f61503d0e34d37f30d55cc8a404726fb1db2c185c95b76f",
        lines: &[
            (1, "pub(super) const MAX_DIFF_ROWS: usize = 10;"),
            (
                19,
                "let original = Self::original_lines(fix, &lines)?.join(\"\\n\");",
            ),
            (
                20,
                "let (removed, removed_truncated) = Self::limited_lines(&original);",
            ),
            (
                21,
                "let (added, added_truncated) = Self::limited_lines(&fix.replacement);",
            ),
            (
                35,
                "if fix.start_line == 0 || fix.start_line > lines.len() || fix.end_line < fix.start_line {",
            ),
            (48, ".take(MAX_DIFF_ROWS)"),
            (52, "(lines, line_count > MAX_DIFF_ROWS)"),
        ],
    },
];
