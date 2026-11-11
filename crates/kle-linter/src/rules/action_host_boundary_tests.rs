use super::*;

#[test]
fn verifies_the_real_count_observer_without_allowing_payload_handlers() -> syn::Result<()> {
    let source =
        include_str!("../../../../tools/kle-storybook/src/root_dispatch_evidence/dispatcher.rs");
    assert!(lint(source)?.is_empty());
    assert!(!lint(&source.replace(".record(", ".interpret("))?.is_empty());
    assert!(!lint(&source.replace("events.len()", "0"))?.is_empty());
    Ok(())
}
use syn::visit::Visit;

fn lint(source: &str) -> syn::Result<Vec<Violation>> {
    let file = syn::parse_file(source)?;
    let mut visitor = Visitor::new("fixture.rs".into());
    visitor.observer_bound = true;
    visitor.visit_file(&file);
    Ok(visitor.violations)
}

#[test]
fn invalid_fixture_syntax_is_an_error_not_an_empty_result() {
    assert!(lint("fn broken(").is_err());
}

#[test]
fn rejects_action_contract_types_and_event_paths() -> syn::Result<()> {
    for source in [
        "enum EditorAction { SaveDocument }",
        "struct EditorActionRequest { action: EditorAction }",
        "enum EditorActionSource { Toolbar }",
        "trait EditorActionControl {}",
        "fn f(event: EditorEvent) { let _ = EditorEvent::ActionRequested(event); }",
    ] {
        assert!(!lint(source)?.is_empty(), "accepted: {source}");
    }
    Ok(())
}

#[test]
fn rejects_host_payload_and_mapping_constructs() -> syn::Result<()> {
    for source in [
        "struct EditorScrollSyncRequest { logical_position: usize }",
        "fn map_save_action() {}",
        "fn dispatch_diagnostic_request() {}",
        "fn f() { let _ = EditorAction::SetViewMode(ViewMode::Split); }",
        "fn f(event: EditorEvent) { assert!(matches!(event, EditorEvent::ActionRequested(_))); }",
    ] {
        assert!(!lint(source)?.is_empty(), "accepted: {source}");
    }
    Ok(())
}

#[test]
fn accepts_generic_receipts_and_source_manifests() -> syn::Result<()> {
    let source = r#"
        struct OpaqueEventReceipt { revision: u64, correlation: u64 }
        struct FeatureManifest { name: &'static str, label: &'static str }
        enum SourceMarker { WorkspaceMarkdownResultJump, DiagnosticPreview }
        fn forward_once(event: OpaqueEvent) -> OpaqueReceipt { consume(event) }
        fn render_diagnostic_action(action: DiagnosticAction) { let _ = action; }
    "#;
    assert!(
        lint(source)?.is_empty(),
        "unexpected violations: {:?}",
        lint(source)?
    );
    Ok(())
}

#[test]
fn accepts_generic_action_word_without_kle_semantics() -> syn::Result<()> {
    let source = "struct ButtonActionReceipt { class: &'static str } fn consume_action(receipt: ButtonActionReceipt) { let _ = receipt; }";
    assert!(
        lint(source)?.is_empty(),
        "unexpected violations: {:?}",
        lint(source)?
    );
    Ok(())
}
