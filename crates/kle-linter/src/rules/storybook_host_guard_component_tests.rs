use super::scan_host_source;
use std::io;

const ALLOWED_KUC_CONFIG: &str = r#"
use katana_ui_core::{
    egui::text_command_surface::{EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfacePresentation},
    text_surface::TextSurfaceProps,
    molecule::command_chrome::CommandChromeDisplayMode,
};
struct HostConfig<'a> {
    presentation: &'a EguiTextCommandSurfacePresentation,
    encoder: &'a EguiTextCommandSurfaceHostProjectionEncoder,
    props: &'a TextSurfaceProps,
    display_mode: CommandChromeDisplayMode,
    label: &'a str,
    accessibility_label: &'a str,
}
fn configure(config: &HostConfig<'_>, engine: &mut EditingEngine, state: &mut AppState) {
    let _ = (config.presentation, config.encoder, config.props.accessibility_label(), config.display_mode, CommandChromeDisplayMode::LabelOnly, config.label, config.accessibility_label);
    engine.apply(state);
}
struct AppState;
struct EditingEngine;
"#;

#[test]
fn independent_storybook_host_role_allows_kuc_presentation_event_and_kle_state() -> io::Result<()> {
    let (file_count, violations) = scan_host_source(ALLOWED_KUC_CONFIG)?;
    assert_eq!(file_count, 1);
    assert!(violations.is_empty());
    Ok(())
}

#[test]
fn component_guard_allows_neutral_proposal_placement_and_macro_strings() -> io::Result<()> {
    let source = r#"
use katana_ui_core::egui::text_command_surface::{TabStripProposal, TabStripTabPlacement};
fn component() {
    let _ = TabStripProposal::new(1, correlation, operation);
    let _ = TabStripTabPlacement::EndOfStrip;
    let _ = serde_json::json!({"description": "egui::Context root.show(ui)", "value": 1});
    let _ = wrapper!(katana_ui_core::egui::text_command_surface::TabStripTabPlacement::EndOfStrip);
}
"#;
    /* WHY: 未知マクロは引数だけを検査し、展開結果の安全性を保証しない。 */
    let (_, violations) = scan_host_source(source)?;
    assert!(violations.is_empty(), "component rejected: {violations:?}");
    Ok(())
}

#[test]
fn component_guard_rejects_ui_and_opaque_local_macros_independently() -> io::Result<()> {
    for source in [
        "use katana_ui_core::egui::Context;",
        "use katana_ui_core::egui as ui; fn f(_: ui::Context) {}",
        "use katana_ui_core::egui::Button;",
        "use katana_ui_core::egui::Label;",
        "use katana_ui_core::egui::*;",
        "fn f(root: Root, ui: UiState) { root.show(ui); }",
        "fn f(root: Root, ui: UiState) { Root::show(root, ui); }",
        "fn f(context: Context) { context.run_ui(input, driver); }",
        "fn f() { wrapper!(nested!((katana_ui_core::egui::Context::default()))); }",
        "fn f() { wrapper!({ root.show(ui) }); }",
        "fn f() { wrapper!({ ui.button(\"hidden\") }); }",
        "fn f() { wrapper!({ ui.label(\"hidden\") }); }",
        "fn f() { wrapper!({ service.text_paint() }); }",
        "fn f() { wrapper!({ root.show::<Kind>(ui) }); }",
        "fn f() { wrapper!({ service.text_paint::<Kind>() }); }",
        "macro_rules! hidden { () => { root.show(ui) }; }",
    ] {
        assert_rejected(source)?;
    }
    Ok(())
}

#[test]
fn component_guard_rejects_deep_kuc_module_alias_context() -> io::Result<()> {
    assert_rejected(
        "use katana_ui_core::egui as first; use first::nested as second; fn f(_: second::Context) {}",
    )
}

#[test]
fn component_guard_rejects_kuc_context_type_alias() -> io::Result<()> {
    assert_rejected("type Alias = katana_ui_core::egui::Context;")
}

#[test]
fn component_guard_rejects_context_hidden_behind_macro_alias() -> io::Result<()> {
    assert_rejected("fn f() { wrapper!(use katana_ui_core::egui as q; q::Context::default()); }")
}

#[test]
fn component_guard_rejects_ui_hidden_behind_macro_alias() -> io::Result<()> {
    assert_rejected("fn f() { wrapper!(use katana_ui_core::egui as q; q::Ui::new()); }")
}

#[test]
fn strict_driver_rejects_fabricated_component_proposal() -> io::Result<()> {
    assert_rejected(
        "#![cfg(test)]\nuse katana_ui_core::egui::text_command_surface::TabStripProposal; fn fabricated() { let _ = TabStripProposal::new(1, correlation, operation); }",
    )
}

#[test]
fn removing_driver_marker_does_not_admit_actual_root_rendering() -> io::Result<()> {
    let source = include_str!("../../../../tools/kle-storybook-host/src/search_navigation/rendered_root_tests/support/render.rs")
        .replacen("#![cfg(test)]", "", 1);
    let (_, violations) = scan_host_source(&source)?;
    assert!(violations.iter().any(|finding| {
        finding.rule == "storybook-host-ui-duplication"
            && finding.message.contains("host widget method")
            && finding.message.contains("`show`")
    }));
    Ok(())
}

#[test]
fn physical_pass_results_helper_is_scanned_as_component() -> io::Result<()> {
    let source = include_str!(
        "../../../../tools/kle-storybook-host/src/search_navigation/rendered_root_tests/support/pass_results.rs"
    );
    let (_, violations) = scan_host_source(source)?;
    assert!(violations.is_empty(), "helper rejected: {violations:?}");
    let (_, violations) = scan_host_source(&format!(
        "{source}\nfn hidden(root: Root, ui: Ui) {{ root.show(ui); }}"
    ))?;
    assert!(
        violations
            .iter()
            .any(|finding| finding.message.contains("`show`"))
    );
    Ok(())
}

#[test]
fn component_data_fields_accessors_and_tracing_context_are_not_rendering() -> io::Result<()> {
    let source = r#"
use tracing_subscriber::layer::Context;
fn observe(_: Context<'_, Subscriber>) {
    let _ = vec![style.text_paint.selection_rgba];
    assert_eq!(descriptor.label(), "data label");
}
"#;
    let (_, violations) = scan_host_source(source)?;
    assert!(
        violations.is_empty(),
        "neutral data rejected: {violations:?}"
    );
    Ok(())
}

fn assert_rejected(source: &str) -> io::Result<()> {
    let (_, violations) = scan_host_source(source)?;
    assert!(
        violations
            .iter()
            .any(|finding| finding.rule == "storybook-host-ui-duplication"),
        "forbidden source accepted: {source}"
    );
    Ok(())
}
