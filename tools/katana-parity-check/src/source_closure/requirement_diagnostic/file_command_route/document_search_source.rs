pub(super) const ARMS: &[&str] = &[
    "AppAction::OpenDocSearch => {
        self.state.search.doc_search_open = true;
        ctx.memory_mut(|m| { m.data.insert_temp(egui::Id::new(\"search_newly_opened\"), true) });
    }",
    "AppAction::ToggleDocSearch => {
        if !self.state.search.doc_search_open {
            self.state.search.doc_search_open = true;
            ctx.memory_mut(|m| { m.data.insert_temp(egui::Id::new(\"search_newly_opened\"), true) });
            self.trigger_action(AppAction::DocSearchQueryChanged);
        } else {
            self.state.search.doc_search_open = false;
            self.state.search.doc_search_matches.clear();
        }
    }",
    "AppAction::DocSearchQueryChanged => self.handle_action_doc_search_changed(),",
    "AppAction::DocSearchNext => self.handle_action_doc_search_next(ctx),",
    "AppAction::DocSearchPrev => self.handle_action_doc_search_prev(ctx),",
];

pub(super) const TOOLBAR: &[&str] = &[
    "if app.state.search.doc_search_open
        && let Some(a) = crate::views::top_bar::search::DocSearchBar::show(ui, &mut app.state.search)
    { out_action = Some(a); }",
    "if let Some(a) = out_action { app.pending_action = a; }",
];

pub(super) const RENDER: &[&str] = &[
    "let response = crate::widgets::SearchBar::new(&mut search_state.doc_search)
        .desired_width(DOC_SEARCH_INPUT_WIDTH)
        .hint_text(crate::i18n::I18nOps::get().search.doc_query_hint.clone())
        .id_source(\"doc_search_bar\")
        .show(ui);",
    "SearchLogic::handle_input_events(ui, &response, action, search_state);",
];

pub(super) const INPUT: &[&str] = &[
    "let is_newly_opened = ui.memory(|m| {
        m.data.get_temp::<bool>(egui::Id::new(\"search_newly_opened\")).unwrap_or(false)
    });",
    "if is_newly_opened {
        response.request_focus();
        ui.memory_mut(|m| { m.data.insert_temp(egui::Id::new(\"search_newly_opened\"), false) });
    }",
    "let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));",
    "let shift_pressed = ui.input(|i| i.modifiers.shift);",
    "let up_pressed = response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::ArrowUp));",
    "let down_pressed = response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::ArrowDown));",
    "if (enter_pressed && !shift_pressed) || down_pressed {
        *action = Some(AppAction::DocSearchNext);
    } else if (enter_pressed && shift_pressed) || up_pressed {
        *action = Some(AppAction::DocSearchPrev);
    }",
    "if response.changed() { *action = Some(AppAction::DocSearchQueryChanged); }",
    "if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        search_state.doc_search_open = false;
    }",
];

pub(super) const QUERY_CHANGED: &[&str] = &[
    "let Some(doc) = self.state.document.active_document() else { return; };",
    "let text = doc.buffer.clone();",
    "self.refresh_doc_search_matches(&text);",
    "if let Some(r) = self.state.search.doc_search_matches.first() {
        let line = crate::views::panels::editor::types::EditorLogicOps::char_index_to_line(
            &text, r.start,
        );
        self.state.scroll.scroll_to_line = Some(line);
    }",
];

pub(super) const REFRESH: &[&str] = &[
    "let query = &self.state.search.doc_search.query;",
    "self.state.search.doc_search_matches = DocSearchOps::compute_matches(query, content);",
    "self.state.search.doc_search_active_index = 0;",
];

pub(super) const COMPUTE: &[&str] = &[
    "let mut matches = Vec::new();",
    "if query.is_empty() { return matches; }",
    "let Ok(re) = regex::RegexBuilder::new(&regex::escape(query)).case_insensitive(true).build()
        else { return matches; };",
    "use pulldown_cmark::{Event, Options, Parser};",
    "let mut options = Options::empty();",
    "options.insert(Options::ENABLE_TABLES);",
    "options.insert(Options::ENABLE_FOOTNOTES);",
    "options.insert(Options::ENABLE_STRIKETHROUGH);",
    "options.insert(Options::ENABLE_TASKLISTS);",
    "options.insert(Options::ENABLE_HEADING_ATTRIBUTES);",
    "let parser = Parser::new_ext(content, options).into_offset_iter();",
    "for (event, range) in parser {
        match event {
            Event::Text(_) | Event::Code(_) => {
                let snippet = &content[range.clone()];
                for mat in re.find_iter(snippet) {
                    let global_byte_start = range.start + mat.start();
                    let global_byte_end = range.start + mat.end();
                    let char_start = content[..global_byte_start].chars().count();
                    let char_end = char_start + content[global_byte_start..global_byte_end].chars().count();
                    matches.push(char_start..char_end);
                }
            }
            _ => {}
        }
    }",
    "matches.sort_by_key(|r| r.start);",
    "matches.dedup();",
    "matches",
];
