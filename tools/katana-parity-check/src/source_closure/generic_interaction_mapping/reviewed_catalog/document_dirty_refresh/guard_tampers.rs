use super::pins;

pub(in super::super) const GUARD_TAMPERS: &[(&str, usize, &str, &str)] = &[
    (
        pins::DOCUMENT,
        150,
        "if self.state.search.doc_search_open {",
        "if !self.state.search.doc_search_open {",
    ),
    (
        pins::DOCUMENT,
        139,
        "if !katana_core::workspace::TreeEntry::path_is_html(&path) {",
        "if katana_core::workspace::TreeEntry::path_is_html(&path) {",
    ),
    (pins::DOCUMENT, 136, "if !changed {", "if changed {"),
    (
        pins::CORE_DOCUMENT,
        71,
        "self.is_dirty = true;",
        "self.is_dirty = false;",
    ),
    (
        "crates/katana-ui/src/shell_ui/shell_ui_update.rs",
        170,
        "if elapsed > DIAGNOSTICS_DEBOUNCE_MS {",
        "if elapsed == 0 {",
    ),
];
