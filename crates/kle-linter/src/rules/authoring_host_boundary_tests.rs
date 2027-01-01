use super::*;
use syn::visit::Visit;

fn lint(source: &str) -> syn::Result<Vec<Violation>> {
    let file = crate::rules::parse_fixture(source)?;
    let mut visitor = Visitor::new("fixture.rs".into(), false);
    visitor.visit_file(&file);
    Ok(visitor.into_violations())
}

#[test]
fn rejects_forbidden_core_types_and_methods() -> syn::Result<()> {
    for source in [
        "struct EditorAuthoringCommand;",
        "enum EditorCodeBlockKind { A }",
        "struct EditorAuthoringMenuState;",
        "struct EditorAuthoringControl;",
        "fn run_authoring_command() {}",
        "impl Editor { fn run_authoring_command(&self) {} }",
        "type Op = MarkdownAuthoringOp;",
        "type Kind = CodeBlockKind;",
    ] {
        assert!(!lint(source)?.is_empty(), "accepted: {source}");
    }
    Ok(())
}

#[test]
fn rejects_action_mapping_transform_and_popup_state() -> syn::Result<()> {
    for source in [
        "fn map_authoring_command() {}",
        "fn command_to_operation() {}",
        "fn map_code_block_kind_to_action() {}",
        "fn markdown_transform() {}",
        "fn f() { let _ = AppAction::AuthorMarkdown; }",
        "struct AuthoringPopupState { cursor: usize, selection_range: usize }",
        "fn authoring_popup() { let active_cursor = 1; }",
    ] {
        assert!(!lint(source)?.is_empty(), "accepted: {source}");
    }
    Ok(())
}

#[test]
fn accepts_static_visual_catalog_and_opaque_forwarding() -> syn::Result<()> {
    let source = r#"
        struct VisualLeaf { label: &'static str, icon: &'static str, order: usize, correlation: u64 }
        static AUTHORING_VISUAL_CATALOG: &[VisualLeaf] = &[];
        fn forward_opaque_event(event: OpaqueEvent) { relay_once(event); }
        fn consume_receipt(receipt: OpaqueReceipt) { dispatch_once(receipt); }
    "#;
    let violations = lint(source)?;
    assert!(
        violations.is_empty(),
        "unexpected violations: {violations:?}"
    );
    Ok(())
}

#[test]
fn accepts_generic_low_level_editor_type() -> syn::Result<()> {
    assert!(lint("struct TextEditor { cursor: usize, selection: Option<usize> }")?.is_empty());
    Ok(())
}

#[test]
fn authoring_semantics_are_exempt_only_in_neutral_semantic_roots() -> syn::Result<()> {
    for path in [
        "crates/katana-language-editor/src/markdown/markdown.rs",
        r"C:\repo\crates\katana-language-editor\src\markdown\markdown.rs",
    ] {
        assert!(is_neutral_semantic(Path::new(path)));
    }
    for path in [
        "crates/katana-language-editor-egui/src/markdown.rs",
        "tools/kle-storybook/src/markdown.rs",
        r"C:\repo\crates\katana-language-editor-egui\src\markdown.rs",
        r"C:\repo\tools\kle-storybook\src\markdown.rs",
    ] {
        assert!(!is_neutral_semantic(Path::new(path)));
        assert!(!lint("fn markdown_transform() {}")?.is_empty());
    }
    Ok(())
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

#[test]
fn descriptive_test_names_do_not_define_authoring_implementations() -> syn::Result<()> {
    let source = "#[test] fn component_raw_ui_differs_from_markdown_command_body() { assert_eq!(actual.text(), expected); }";
    assert!(lint(source)?.is_empty());
    assert!(!lint("fn component_raw_ui_differs_from_markdown_command_body() {}")?.is_empty());
    assert!(!lint("#[cfg(test)] fn markdown_transform() {}")?.is_empty());
    Ok(())
}

#[test]
fn named_test_bodies_still_reject_actions_transforms_and_local_ui_state() -> syn::Result<()> {
    for source in [
        "#[test] fn markdown_transform() { let _ = AppAction::AuthorMarkdown; }",
        "#[test] fn markdown_transform() { value.apply_markdown(); }",
        "#[test] fn authoring_popup() { let selection_range = 1; }",
        "#[test] fn checks_delegation() { let _ = MarkdownAuthoringOp; }",
    ] {
        assert!(!lint(source)?.is_empty(), "accepted: {source}");
    }
    Ok(())
}

#[path = "authoring_host_boundary_workspace_tests.rs"]
mod workspace;
