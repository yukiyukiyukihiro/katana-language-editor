pub(super) const FRAME_START: &str = "self.handle_shortcuts(ctx);";
pub(super) const FRAME: &[&str] = &[
    FRAME_START,
    "super::dropped_files::DroppedFileOps::queue(self, ctx);",
    "self.poll_explorer_load(ctx);",
    "if let Some(path) = self.pending_document_loads.pop_front() {
        self.handle_select_document(path, false);
        ctx.request_repaint();
    }",
    "self.tick_update_check(ctx);",
    "self.poll_update_install(ctx);",
    "self.poll_update_check(ctx);",
    "self.poll_changelog(ctx);",
    "self.poll_export(ctx);",
    "self.poll_linter_docs(ctx);",
    "self.poll_url_source(ctx);",
    "self.poll_html_browser_navigation(ctx);",
    "self.tick_diagnostics(ctx);",
    "let editor_focused = matches!(
        crate::state::shortcut_context::ShortcutContextResolver::resolve(&self.state, ctx),
        crate::state::shortcut_context::ShortcutContext::Editor
    );",
    "crate::native_menu::NativeMenuOps::update_availability(&self.state, editor_focused);",
    "let native_action = crate::native_menu::NativeMenuOps::poll(ShellUiOps::open_folder_dialog);",
    "if !matches!(native_action, AppAction::None) { self.pending_action = native_action; }",
    "let action = self.take_action();",
    "crate::views::panels::preview::PreviewLogicOps::invalidate_preview_image_cache(ctx, &action,);",
    "self.process_action(ctx, action);",
    "theme_colors",
];
pub(super) const TAKE: &[&str] = &["std::mem::replace(&mut self.pending_action, AppAction::None)"];
pub(super) const PROCESS: &[&str] = &["self.dispatch_action(ctx, action);"];
pub(super) const SAVE: &[&str] = &[
    "let Some(idx) = self.state.document.active_doc_idx else { return; };",
    "if !self.state.document.open_documents[idx].is_dirty { return; }",
    "use crate::state::document::VirtualPathExt as _;",
    "if self.state.document.open_documents[idx].path.is_virtual_path() {
        self.state.document.open_documents[idx].is_dirty = false;
        return;
    }",
    "if let Err(e) = self.fs.save_document(&mut self.state.document.open_documents[idx]) {
        self.state.layout.status_message = Some((
            crate::i18n::I18nOps::tf(
                &crate::i18n::I18nOps::get().status.save_failed,
                &[(\"error\", &e.to_string())],
            ),
            crate::app_state::StatusType::Error,
        ));
        return;
    }",
    "self.state.layout.status_message = Some((
        crate::i18n::I18nOps::get().status.saved.clone(),
        crate::app_state::StatusType::Success,
    ));",
    "let path = self.state.document.open_documents[idx].path.clone();",
    "if katana_core::workspace::TreeEntry::path_is_html(&path) {
        self.schedule_html_preview_refresh(&path);
    }",
    "self.pending_action = crate::app_state::AppAction::RefreshDiagnostics;",
];
