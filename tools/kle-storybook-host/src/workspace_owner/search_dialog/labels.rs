use super::WorkspaceDialogLabels;
use crate::FilenameDialogLabels;
use katana_ui_core::egui::text_command_surface::KucDialogControls;

impl WorkspaceDialogLabels {
    pub fn english() -> Self {
        Self {
            filename: FilenameDialogLabels {
                title: "Search".into(),
                mode: "Filename".into(),
                match_case: "Match case".into(),
                match_word: "Match whole word".into(),
                use_regex: "Use regular expression".into(),
                controls: controls(),
            },
            filename_query_hint: "Search by filename…".into(),
            filename_include_hint: "Include (comma-separated)".into(),
            filename_exclude_hint: "Exclude (comma-separated)".into(),
            markdown_mode: "Markdown content".into(),
            markdown_query_hint: "Search Markdown content…".into(),
            markdown_history_heading: "Recent Searches".into(),
            markdown_line_prefix: "Ln ".into(),
        }
    }
}

fn controls() -> KucDialogControls {
    KucDialogControls {
        cancel: "Cancel".into(),
        select: "Select".into(),
        search: "Search".into(),
        include: "Include".into(),
        exclude: "Exclude".into(),
        clear_history: "Clear history".into(),
        delete_history: "Delete history".into(),
        empty: "No results".into(),
    }
}
