pub(super) const WRAP: &[&str] = &[
    "let before = &buffer[..lo];",
    "let after = &buffer[hi..];",
    "let inner = if selected.is_empty() { \"text\".to_string() } else { selected.to_string() };",
    "let inserted = format!(\"{prefix}{inner}{suffix}\");",
    "let new_cursor_start = before.len() + prefix.len();",
    "let new_cursor_end = new_cursor_start + inner.len();",
    "AuthoringTransform {
        buffer: format!(\"{before}{inserted}{after}\"),
        cursor_start: new_cursor_start,
        cursor_end: new_cursor_end,
    }",
];
pub(super) const PREFIX: &[&str] = &[
    r"let line_start = buffer[..lo].rfind('\n').map(|n| n + 1).unwrap_or(0);",
    "let before = &buffer[..line_start];",
    "let after = &buffer[line_start..];",
    "let new_offset = line_start + prefix.len() + (lo - line_start);",
    "AuthoringTransform {
        buffer: format!(\"{before}{prefix}{after}\"),
        cursor_start: new_offset,
        cursor_end: new_offset,
    }",
];
pub(super) const CURSOR_STATE: &[&str] = &[
    "if let Some(mut ts) = egui::TextEdit::load_state(ui.ctx(), editor_id) {
    let new_range = egui::text::CCursorRange {
        primary: egui::text::CCursor {
            index: egui::text::CharIndex(char_end), prefer_next_row: false,
        },
        secondary: egui::text::CCursor {
            index: egui::text::CharIndex(char_start), prefer_next_row: false,
        },
        h_pos: None,
    };
    ts.cursor.set_char_range(Some(new_range));
    egui::TextEdit::store_state(ui.ctx(), editor_id, ts);
}",
];
pub(super) const UPDATE: &[&str] = &[
    "let Some(idx) = self.state.document.active_doc_idx else { return; };",
    "let (path, changed) = {
        let doc = &mut self.state.document.open_documents[idx];
        let before_revision = doc.revision;
        doc.update_buffer(content.clone());
        (doc.path.clone(), doc.revision != before_revision)
    };",
    "if !changed { return; }",
    "if !katana_core::workspace::TreeEntry::path_is_html(&path) {
        let concurrency = self.state.config.settings.settings().performance.resolved_diagram_concurrency();
        self.full_refresh_preview(&path, &content, true, concurrency);
    }",
    "if self.state.search.doc_search_open { self.refresh_doc_search_matches(&content); }",
    "self.state.diagnostics.last_buffer_update = Some(std::time::Instant::now());",
];
pub(super) const DIRTY: &[&str] = &[
    "let new = content.into();",
    "if self.buffer != new {
        self.buffer = new;
        self.is_dirty = true;
        self.revision = self.revision.wrapping_add(1);
    }",
];
pub(super) const CONSTRUCTOR: &[&str] = &["Self {
    document, workspace_root, scroll, action, sync_scroll, doc_search_matches,
    doc_search_active_index, cursor_range_out, pending_cursor, diagnostics,
}"];
