use super::super::super::reviewed_source::SourcePin;

pub(super) const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch.rs";
pub(super) const TERTIARY: &str = "crates/katana-ui/src/app/action/dispatch_tertiary.rs";
pub(super) const DOCUMENT: &str = "crates/katana-ui/src/app/action/process_document.rs";
pub(super) const LINTER: &str = "crates/katana-ui/src/app/action/process_linter.rs";
pub(super) const DOCUMENT_EDIT: &str = "crates/katana-ui/src/app/document_edit.rs";
pub(super) const REVIEW: &str = "crates/katana-ui/src/app/diff_review.rs";
pub(super) const APPLY: &str = "crates/katana-ui/src/app/diff_review_apply_helpers.rs";

pub(super) const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: DISPATCH,
        sha256: "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc",
        lines: &[
            (36, "AppAction::SelectDocumentAndJump {"),
            (40, "} => self.handle_action_select_and_jump(path, line),"),
            (63, "AppAction::ApplyLintFixesForFiles(batches) => {"),
            (64, "self.handle_apply_lint_fixes_for_files(ctx, batches)"),
        ],
    },
    SourcePin {
        path: TERTIARY,
        sha256: "sha256:115375ae436daeb437d16e6847c70c5b229284a5c1f6f684c36e6c744573d2ea",
        lines: &[
            (90, "AppAction::OpenLinterDoc(rule_id, docs_url) => {"),
            (91, "self.handle_open_linter_doc(ctx, rule_id, docs_url);"),
        ],
    },
    SourcePin {
        path: DOCUMENT,
        sha256: "sha256:db321433bc6083cf1040223c88fccf2d9b0460e1b522189ca3418bf5266ea408",
        lines: &[
            (
                154,
                "pub(super) fn handle_action_select_and_jump(&mut self, path: std::path::PathBuf, line: usize) {",
            ),
            (155, "self.handle_select_document(path, true);"),
            (157, "self.state.layout.show_search_modal = false;"),
            (164, "self.state.set_active_view_mode(ViewMode::CodeOnly);"),
            (166, "self.state.scroll.scroll_to_line = Some(line);"),
        ],
    },
    SourcePin {
        path: LINTER,
        sha256: "sha256:03665d00724a2c64e3e03ca5526d45fbc374aa3c26e7137a1468915c37fe6e97",
        lines: &[
            (
                12,
                "let identity = LinterDocIdentity::for_current_language(&rule_id);",
            ),
            (
                16,
                "self.open_virtual_linter_doc(ctx, &identity, &content);",
            ),
            (24, "let request = ehttp::Request::get(&raw_url);"),
            (57, "Ok((cache_key, Ok(content))) => {"),
            (
                62,
                "self.open_virtual_linter_doc(ctx, &identity, &content);",
            ),
            (65, "Ok((cache_key, Err(err))) => {"),
            (
                68,
                "format!(\"Failed to fetch {} docs: {}\", identity.status_label(), err),",
            ),
            (87, "let virtual_path = identity.virtual_path();"),
            (101, "self.state.document.active_doc_idx = Some(idx);"),
            (
                104,
                "self.state.document.active_doc_idx = Some(self.state.document.open_documents.len() - 1);",
            ),
            (
                109,
                ".set_active_view_mode(crate::app_state::ViewMode::PreviewOnly);",
            ),
            (
                112,
                "self.pending_action = AppAction::RefreshDocument { is_manual: false };",
            ),
        ],
    },
    SourcePin {
        path: DOCUMENT_EDIT,
        sha256: "sha256:cf90a422c2000a2ab320379a99f0885a39d211290e0ced3d581bebb13546a3b7",
        lines: &[
            (99, "fn handle_apply_lint_fixes_for_files("),
            (104, "self.open_lint_fix_review(batches);"),
        ],
    },
    SourcePin {
        path: REVIEW,
        sha256: "sha256:ee62ac1aa16992cba03c799a510b428e6859e805523f329bc0c2ab5919b936f3",
        lines: &[
            (
                70,
                "fn open_lint_fix_review(&mut self, batches: Vec<crate::app_action::LintFixBatch>) {",
            ),
            (76, "if batch.fixes.is_empty() {"),
            (
                80,
                "if let Some(before) = self.resolve_lint_fix_review_source(&target_path, batch.source)",
            ),
            (88, "if review_files.is_empty() {"),
            (92, "let review_path = LintFixReviewPath::path();"),
            (
                123,
                "fn handle_confirm_current_diff_review_file(&mut self, ctx: &eframe::egui::Context) {",
            ),
            (134, "if !self.apply_diff_review_file_content(ctx, &file) {"),
            (
                143,
                "fn handle_reject_current_diff_review_file(&mut self) {",
            ),
            (145, "review.mark_current(DiffReviewDecision::Rejected);"),
        ],
    },
    SourcePin {
        path: APPLY,
        sha256: "sha256:8a5230f29775a0717d8e2fcba010fec2b520414b047a3bd988c5e31b4e00c8af",
        lines: &[
            (57, "doc.buffer = content.clone();"),
            (
                64,
                "self.record_diff_review_undo(ctx, &path, &before, &content);",
            ),
            (
                72,
                "self.full_refresh_preview(&path, &content, true, concurrency);",
            ),
            (77, "self.handle_action_refresh_diagnostics();"),
            (
                93,
                "crate::editor_undo::EditorUndoOps::record_external_change(",
            ),
        ],
    },
];
