pub(super) const BUTTONS: &[&str] = &["ui.add_enabled_ui(has_matches, |ui| {
    if ui.add(crate::Icon::ArrowDown.button(ui, crate::icon::IconSize::Medium).min_size(button_size),)
        .on_hover_text(crate::i18n::I18nOps::get().search.doc_search_next.clone()).clicked()
    {
        *action = Some(AppAction::DocSearchNext);
    }
    if ui.add(crate::Icon::ArrowUp.button(ui, crate::icon::IconSize::Medium).min_size(button_size),)
        .on_hover_text(crate::i18n::I18nOps::get().search.doc_search_prev.clone()).clicked()
    {
        *action = Some(AppAction::DocSearchPrev);
    }
});"];

pub(super) const ACTIVE_DOCUMENT: &str =
    "let Some(doc) = self.state.document.active_document() else { return; };";
pub(super) const HANDLER_START: &str =
    "if let Some(result) = crate::app::doc_search::DocSearchOps::";
pub(super) const HANDLER_END: &str = "(
    &self.state.search.doc_search_matches, self.state.search.doc_search_active_index, &doc.buffer,
) {
    self.state.search.doc_search_active_index = result.new_active_index;
    self.state.scroll.last_scroll_to_line = None;
    self.state.scroll.scroll_to_line = result.scroll_to_line;
    ctx.data_mut(|d| {
        d.insert_temp(egui::Id::new(\"katana_preview_search_scroll_pending\"), true);
    });
}";
pub(super) const EMPTY: &str = "if matches.is_empty() { return None; }";
pub(super) const SELECT: &str = "let r = &matches[new_index];";
pub(super) const LINE: &str =
    "let line = crate::views::panels::editor::types::EditorLogicOps::char_index_to_line(
    buffer, r.start,
);";
pub(super) const RESULT: &str =
    "Some(SearchNavResult { new_active_index: new_index, scroll_to_line: Some(line), })";

pub(super) const VIEWER: &[&str] = &[
    "if let Some(idx) = search_active_index { viewer = viewer.search_active_match_index(idx); }",
    "let search_scroll_pending = ui.ctx().data(|d| {
        d.get_temp(egui::Id::new(\"katana_preview_search_scroll_pending\")).unwrap_or(false)
    });",
    "viewer = viewer.search_scroll_pending(search_scroll_pending);",
];
pub(super) const INLINE: &[&str] = &["if is_active && self.search_scroll_pending {
    self.flush_pending_inline(ui, max_width);
    ui.scroll_to_cursor(Some(egui::Align::Center));
    self.search_scroll_pending = false;
}"];
pub(super) const CODE: &[&str] = &["if let Some(range) = &active_highlight {
    if *search_scroll_pending {
        let cursor_start = egui::text::CCursor::new(range.start);
        let cursor_end = egui::text::CCursor::new(range.end);
        let pos_start = galley.pos_from_cursor(cursor_start).min;
        let pos_end = galley.pos_from_cursor(cursor_end).max;
        let jump_rect = egui::Rect::from_min_max(
            response.rect.min + pos_start.to_vec2(), response.rect.min + pos_end.to_vec2(),
        );
        ui.scroll_to_rect(jump_rect, Some(egui::Align::Center));
        *search_scroll_pending = false;
    }
}"];
