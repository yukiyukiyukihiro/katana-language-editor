use super::*;
use std::path::Path;
use syn::visit::Visit;

fn lint(source: &str) -> syn::Result<Vec<Violation>> {
    let file = syn::parse_file(source)?;
    let mut visitor = Visitor::new("crates/katana-language-editor/src/fixture.rs".into());
    visitor.observer_bound = true;
    visitor.visit_file(&file);
    Ok(visitor.violations)
}

#[test]
fn invalid_fixture_syntax_is_an_error_not_an_empty_result() {
    assert!(lint("fn broken(").is_err());
}

#[test]
fn accepts_opaque_projection_and_closed_receipts() -> syn::Result<()> {
    let source = r#"
        use katana_ui_core::text_command_surface::{
            EguiTextCommandSurfaceHostProjectionLease,
            EguiTextCommandSurfaceRootEventDispatchReceipt,
            EguiTextCommandSurfaceRootEventForwardingReceipt,
            FullTextCommandSurfaceScenarioId,
        };
        use katana_ui_core::egui::OpaqueRootArtifactReceipt;
        use katana_language_editor_egui::KucRootBindingReceipt;
        fn forward(
            lease: EguiTextCommandSurfaceHostProjectionLease,
            scenario: FullTextCommandSurfaceScenarioId,
            dispatch: EguiTextCommandSurfaceRootEventDispatchReceipt,
            forwarding: EguiTextCommandSurfaceRootEventForwardingReceipt,
            artifact: OpaqueRootArtifactReceipt,
            receipt: KucRootBindingReceipt,
        ) { host.forward(lease, scenario, dispatch, forwarding, artifact, receipt); }
    "#;
    assert!(
        lint(source)?.is_empty(),
        "unexpected violations: {:?}",
        lint(source)?
    );
    Ok(())
}

#[test]
fn verifies_the_real_count_observer_without_allowing_payload_handlers() -> syn::Result<()> {
    let source =
        include_str!("../../../../tools/kle-storybook/src/root_dispatch_evidence/dispatcher.rs");
    assert!(lint(source)?.is_empty());
    assert!(!lint(&source.replace(".record(", ".interpret("))?.is_empty());
    assert!(!lint(&source.replace("events.len()", "0"))?.is_empty());
    Ok(())
}

#[test]
fn accepts_only_exact_closed_receipt_class_paths() -> syn::Result<()> {
    for variant in ["StatusBar", "DiagnosticsList"] {
        let prefix = "katana_ui_core::egui::text_command_surface";
        let class = "EguiTextCommandSurfaceRootEventChildClass";
        let source = format!("fn record() {{ let _ = {prefix}::{class}::{variant}; }}");
        assert!(lint(&source)?.is_empty(), "rejected: {source}");
        for wrong in [
            format!("fn record() {{ let _ = Other::{variant}; }}"),
            format!("fn record() {{ let _ = foo::{class}::{variant}; }}"),
            source.replace(class, "LocalClass"),
            source.replace("katana_ui_core", "local_core"),
            source.replace(class, &format!("{class}::<{variant}>")),
            format!("use {prefix}::{variant};"),
        ] {
            assert!(!lint(&wrong)?.is_empty(), "accepted: {wrong}");
        }
    }
    Ok(())
}

#[test]
fn rejects_imports_definitions_and_fully_qualified_usage() -> syn::Result<()> {
    for source in [
        "use katana_ui_core::molecule::StatusBar;",
        "use katana_ui_core::molecule::DiagnosticsList as Problems;",
        "struct StatusBarState { diagnostics_list: DiagnosticsList }",
        "type Local = katana_ui_core::egui::EguiDiagnosticsListAdapter;",
        "fn render(ui: &mut egui::Ui) { let action = StatusBarAction::Activate; let _ = action; ui.label(\"x\"); }",
        "fn send(event: DiagnosticsListEvent) { let _ = event; }",
        "fn use_lease(lease: StatusDiagnosticsProjectionLease) { let _ = lease; }",
        "fn status_bar_render() {}",
    ] {
        assert!(!lint(source)?.is_empty(), "accepted: {source}");
    }
    Ok(())
}

#[test]
fn rejects_renamed_imports_and_snake_case_state() -> syn::Result<()> {
    for source in [
        "use foo::StatusBarAction as LocalAction;",
        "use foo::DiagnosticsListEvent as LocalEvent;",
        "struct State { status_bar_visible: bool, diagnostics_list_items: usize }",
        "fn update(status_diagnostics_projection_lease: usize) { let _ = status_diagnostics_projection_lease; }",
    ] {
        assert!(!lint(source)?.is_empty(), "accepted: {source}");
    }
    Ok(())
}

#[test]
fn does_not_inspect_cfg_test_modules() -> syn::Result<()> {
    let source = "#[cfg(test)] mod tests { struct StatusBarState { diagnostics_list: usize } }";
    assert!(
        lint(source)?.is_empty(),
        "unexpected violations: {:?}",
        lint(source)?
    );
    Ok(())
}

#[test]
fn targets_only_kle_runtime_and_storybook_paths() {
    assert!(patterns::is_target(Path::new(
        "crates/katana-language-editor/src/lib.rs"
    )));
    assert!(patterns::is_target(Path::new(
        "crates/katana-language-editor-egui/src/lib.rs"
    )));
    assert!(patterns::is_target(Path::new(
        "tools/kle-storybook/src/main.rs"
    )));
    assert!(!patterns::is_target(Path::new(
        "crates/katana-ui-core/src/lib.rs"
    )));
}
