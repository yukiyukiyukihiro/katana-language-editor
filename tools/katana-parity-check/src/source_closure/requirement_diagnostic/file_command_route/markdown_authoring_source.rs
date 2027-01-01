pub(super) const PRELUDE: &[&str] = &[
    "let lo = sel_start.min(sel_end).min(buffer.len());",
    "let hi = sel_start.max(sel_end).min(buffer.len());",
    "let selected = &buffer[lo..hi];",
];

pub(super) const HANDLER: &[&str] = &[
    "let Some(doc) = self.state.active_document_mut() else { return; };",
    "if doc.is_reference { return; }",
    "let buffer = doc.buffer.clone();",
    "let (sel_start, sel_end) = self.editor_cursor_range.map(|r| {
        let lo = r.primary.index.min(r.secondary.index);
        let hi = r.primary.index.max(r.secondary.index);
        let lo_byte = buffer.char_indices().nth(lo.0).map(|(i, _)| i).unwrap_or(buffer.len());
        let hi_byte = buffer.char_indices().nth(hi.0).map(|(i, _)| i).unwrap_or(buffer.len());
        (lo_byte, hi_byte)
    }).unwrap_or((buffer.len(), buffer.len()));",
    "let transform = MarkdownAuthoringOps::apply(&buffer, sel_start, sel_end, op);",
    "self.handle_update_buffer(transform.buffer.clone());",
    "let safe_start = transform.cursor_start.min(transform.buffer.len());",
    "let safe_end = transform.cursor_end.min(transform.buffer.len());",
    "let new_char_start = transform.buffer[..safe_start].chars().count();",
    "let new_char_end = transform.buffer[..safe_end].chars().count();",
    "self.pending_editor_cursor = Some((new_char_start, new_char_end));",
];
