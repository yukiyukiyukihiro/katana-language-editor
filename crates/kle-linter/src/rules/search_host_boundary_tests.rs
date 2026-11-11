use super::*;
use syn::visit::Visit;

fn lint(source: &str) -> Vec<Violation> {
    let Ok(file) = syn::parse_file(source) else {
        return Vec::new();
    };
    let mut visitor = Visitor::new("fixture.rs".into());
    visitor.visit_file(&file);
    visitor.violations
}

#[test]
fn rejects_search_semantic_items_and_bindings() {
    for source in [
        "struct SearchState { active_index: usize, match_ranges: Vec<usize> }",
        "struct DocumentSearchQuery { query: String }",
        "enum DocumentSearchResult { Match { content: String } }",
        "fn f() { let regex_pattern = String::new(); let search_ranges = Vec::new(); }",
        "impl Editor { fn find_next(&mut self) {} }",
        "fn compute_matches() {}",
    ] {
        assert!(!lint(source).is_empty(), "accepted: {source}");
    }
}

#[test]
fn rejects_mutation_reached_from_search_code() {
    assert!(
        !lint("fn search_document(content: &mut String) { content.replace_range(.., \"x\"); }")
            .is_empty()
    );
    assert!(
        !lint("fn find_matches(content: &mut String) { replace_char_range(content); }").is_empty()
    );
}

#[test]
fn rejects_katana_search_action_mapping() {
    assert!(!lint("fn map() { let _ = EditorAction::Find; }").is_empty());
}

#[test]
fn accepts_kuc_opaque_types_display_scenarios_and_low_level_utility() {
    let source = r#"use katana_ui_core::molecule::structured::{ReplaceMode, SearchOptions}; struct SearchMotionSequence { stages: usize } enum FeatureGroup { DocumentFind, WorkspaceSearchResults } fn search_control_strings() -> String { "Search ⭐️".to_string() } fn replace_char_range(content: &mut String) { content.replace_range(.., "x"); }"#;
    assert!(
        lint(source).is_empty(),
        "unexpected violations: {:?}",
        lint(source)
    );
}

#[test]
fn accepts_opaque_forwarding_without_semantic_processing() {
    let source = "fn forward_once(event: KucSearchEvent) { host.forward_events_once(event); }";
    assert!(
        lint(source).is_empty(),
        "unexpected violations: {:?}",
        lint(source)
    );
}

#[test]
fn accepts_search_observation_copied_from_the_private_host() {
    let source = r#"
        struct ObservedSearch {
            query: String,
            matches: Option<Vec<std::ops::Range<usize>>>,
            active_index: Option<usize>,
        }
        impl From<WorkspaceSearchView> for ObservedSearch {
            fn from(view: WorkspaceSearchView) -> Self {
                Self { query: view.query, matches: view.matches, active_index: view.active_index }
            }
        }
    "#;
    assert!(lint(source).is_empty(), "observational copy was rejected");
}

#[test]
fn observation_name_does_not_authorize_storybook_search_semantics() {
    for source in [
        "struct ObservedSearch; impl ObservedSearch { fn find_matches(&self) {} }",
        "struct ObservedSearch; impl ObservedSearch { fn replace_all(&mut self) {} }",
        "fn search_observation(text: &mut String) { text.replace_range(.., \"x\"); }",
    ] {
        assert!(!lint(source).is_empty(), "accepted semantics: {source}");
    }
}

#[test]
fn semantic_search_is_scoped_to_neutral_semantic_roots() {
    let semantic = "struct SearchResult { match_ranges: Vec<usize> } fn find_matches() {}";
    for path in [
        "crates/katana-language-editor/src/search/search.rs",
        r"C:\repo\crates\katana-language-editor\src\search\search.rs",
    ] {
        assert!(is_neutral_semantic(Path::new(path)));
    }
    for path in [
        "crates/katana-language-editor-egui/src/search.rs",
        "tools/kle-storybook/src/search.rs",
        r"C:\repo\crates\katana-language-editor-egui\src\search.rs",
        r"C:\repo\tools\kle-storybook\src\search.rs",
    ] {
        assert!(!is_neutral_semantic(Path::new(path)));
        assert!(!lint(semantic).is_empty(), "accepted in {path}");
    }
}

#[test]
fn target_scope_is_stable_across_path_separator_forms() {
    for path in [
        "crates/katana-language-editor/src/lib.rs",
        "C:/repo/crates/katana-language-editor/src/lib.rs",
        "crates/katana-language-editor/src\\lib.rs",
        "C:\\repo\\crates\\katana-language-editor\\src\\lib.rs",
        "C:/repo\\crates/katana-language-editor\\src/lib.rs",
        "crates/katana-language-editor-egui/src/lib.rs",
        "C:/repo/crates/katana-language-editor-egui/src/lib.rs",
        "crates/katana-language-editor-egui/src\\lib.rs",
        "C:\\repo\\crates\\katana-language-editor-egui\\src\\lib.rs",
        "C:/repo\\crates/katana-language-editor-egui\\src/lib.rs",
        "tools/kle-storybook/src/lib.rs",
        "C:/repo/tools/kle-storybook/src/lib.rs",
        "tools/kle-storybook/src\\lib.rs",
        "C:\\repo\\tools\\kle-storybook\\src\\lib.rs",
        "C:/repo\\tools/kle-storybook\\src/lib.rs",
    ] {
        assert!(is_target(Path::new(path)), "missed target: {path}");
    }
}

#[test]
fn target_scope_excludes_unrelated_and_private_host_paths() {
    for path in [
        "crates/other/src/lib.rs",
        "tools/kle-storybook-host/src/lib.rs",
        "C:\\repo\\tools\\kle-storybook-host\\src\\lib.rs",
    ] {
        assert!(!is_target(Path::new(path)), "unexpected target: {path}");
    }
}
