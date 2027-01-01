use super::super::Visitor;
use super::super::io_boundary::StdAliasScopes;
use syn::visit::Visit;

fn violations(source: &str) -> Result<usize, syn::Error> {
    let file = syn::parse_file(source)?;
    let mut visitor = Visitor {
        file: "crates/katana-language-editor/src/markdown/formatter.rs".into(),
        violations: Vec::new(),
        std_aliases: StdAliasScopes::default(),
        semantic: true,
    };
    visitor.visit_file(&file);
    Ok(visitor.violations.len())
}

#[test]
fn permits_only_canonical_markdown_metadata_reference() -> Result<(), syn::Error> {
    assert_eq!(
        violations(
            "fn f() { let _ = ::katana_markdown_linter::MarkdownFormatter::layout_lint_options(); }"
        )?,
        0
    );
    Ok(())
}

#[test]
fn rejects_ui_tokens_in_arguments_and_neighboring_items() -> Result<(), syn::Error> {
    for source in [
        "fn f() { let _ = ::katana_markdown_linter::MarkdownFormatter::layout_lint_options(widget::Ui); }",
        "fn f() { let _ = ::katana_markdown_linter::MarkdownFormatter::layout_lint_options(); } struct UiWidget;",
    ] {
        assert!(violations(source)? > 0, "accepted: {source}");
    }
    Ok(())
}

#[test]
fn rejects_closure_ui_tokens_inside_canonical_path_arguments() -> Result<(), syn::Error> {
    let source = "fn f() { let _ = ::katana_markdown_linter::MarkdownFormatter::layout_lint_options(|| widget::Ui); }";
    assert!(violations(source)? > 0);
    Ok(())
}

#[test]
fn rejects_relative_alias_method_and_incomplete_paths() -> Result<(), syn::Error> {
    for source in [
        "fn f() { let _ = katana_markdown_linter::MarkdownFormatter::layout_lint_options(); }",
        "fn f() { let _ = ::alias::MarkdownFormatter::layout_lint_options(); }",
        "fn f() { let _ = ::katana_markdown_linter::Other::layout_lint_options(); }",
        "fn f() { let _ = ::katana_markdown_linter::MarkdownFormatter::layout_lint_options::<usize>(); }",
        "fn f() { let _ = ::katana_markdown_linter::MarkdownFormatter::layout_lint_options::extra; }",
        "fn layout_lint_options() {}",
        "struct MarkdownFormatter; fn f() { MarkdownFormatter::layout_lint_options(); }",
    ] {
        assert!(violations(source)? > 0, "accepted: {source}");
    }
    Ok(())
}

#[test]
fn rejects_forged_external_namespace_bindings() -> Result<(), syn::Error> {
    for source in [
        "extern crate self as katana_markdown_linter;",
        "extern crate impostor as katana_markdown_linter;",
    ] {
        assert!(violations(source)? > 0, "accepted: {source}");
    }
    Ok(())
}

#[test]
fn permits_normal_external_crate_binding() -> Result<(), syn::Error> {
    assert_eq!(violations("extern crate katana_markdown_linter;")?, 0);
    Ok(())
}
