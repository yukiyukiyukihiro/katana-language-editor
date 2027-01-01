use super::super::test_driver;
use crate::diagnostics::Violation;
use std::path::Path;

#[path = "storybook_host_guard_test_pass_tests.rs"]
mod pass_tests;
#[path = "storybook_host_guard_pattern_macro_tests.rs"]
mod pattern_macro_tests;
#[path = "storybook_host_guard_driver_quality_tests.rs"]
mod quality_tests;
#[path = "storybook_host_guard_v3_negative_tests.rs"]
mod v3_negative_tests;

#[path = "storybook_host_guard_real_driver_sources.rs"]
mod sources;
pub(super) use sources::ROOT_FILES;

pub(super) fn scan(name: &str, source: &str) -> syn::Result<Vec<Violation>> {
    let syntax = syn::parse_file(source)?;
    assert!(test_driver::is_strict_test_driver_file(&syntax));
    Ok(test_driver::scan(Path::new(name), &syntax))
}

pub(super) fn real_render() -> &'static str {
    const ROOT_RENDER_INDEX: usize = 3;
    ROOT_FILES[ROOT_RENDER_INDEX].1
}

pub(super) fn changed_render(from: &str, to: &str) -> String {
    let source = real_render();
    assert_eq!(
        source.matches(from).count(),
        1,
        "mutation must affect the real driver once"
    );
    source
        .replacen(from, to, 1)
        .replace("fn render", "fn drive")
}

pub(super) fn rejected(source: &str) -> syn::Result<()> {
    let findings = scan("arbitrary.rs", source)?;
    assert!(!findings.is_empty(), "unsafe driver passed: {source}");
    Ok(())
}

#[test]
fn actual_five_root_sources_parse_and_pass_without_simplification() -> syn::Result<()> {
    let mut all_findings = Vec::new();
    for (name, source) in ROOT_FILES {
        let findings = scan(name, source)?;
        all_findings.extend(findings);
    }
    assert!(
        all_findings.is_empty(),
        "real root sources: {all_findings:?}"
    );
    Ok(())
}

#[test]
fn p1_canonical_api_surface_is_closed_on_every_real_file() -> syn::Result<()> {
    for (_, source) in ROOT_FILES {
        for extra in [
            "use egui::TextEdit;",
            "use widgets::Button as Secret;",
            "use katana_ui_core::egui::text_command_surface::CustomWidget;",
        ] {
            rejected(&format!("{source}\n{extra}"))?;
        }
    }
    Ok(())
}

#[test]
fn p1_extern_crate_widget_alias_is_rejected_on_every_real_file() -> syn::Result<()> {
    for (_, source) in ROOT_FILES {
        rejected(&format!(
            "{source}\nextern crate egui as backend; fn localwidget() {{ let _ = backend::Label::new(\"local\"); }}"
        ))?;
    }
    Ok(())
}

#[test]
fn p1_import_generic_and_receiver_shadows_are_rejected() -> syn::Result<()> {
    for (from, to) in [
        ("fn render(", "fn render<EguiTextCommandSurfaceHostRoot>("),
        (
            "    let mut frame = PassResults::default();",
            "    let root = opaque_root();\n    let mut frame = PassResults::default();",
        ),
        (
            "    let mut frame = PassResults::default();",
            "    use other::Root as EguiTextCommandSurfaceHostRoot;\n    let mut frame = PassResults::default();",
        ),
    ] {
        rejected(&changed_render(from, to))?;
    }
    rejected(&format!(
        "{}\nstruct EguiTextCommandSurfaceHostRoot;",
        real_render()
    ))?;
    Ok(())
}

#[test]
fn p1_closure_widgets_ui_aliases_and_unknown_paths_are_rejected() -> syn::Result<()> {
    for (from, to) in [
        (
            "|ui| frame.record(root.show(ui))",
            "|ui| { ui.label(\"local\"); frame.record(root.show(ui)); }",
        ),
        (
            "|ui| frame.record(root.show(ui))",
            "|ui| { let surface = ui; surface.label(\"local\"); frame.record(root.show(ui)); }",
        ),
        (
            "let mut output = context.run_ui",
            "let context = opaque_context();\n    let mut output = context.run_ui",
        ),
        (
            "|ui| {\n        egui::CentralPanel",
            "|ui| { let surface = ui; surface.label(\"local\");\n        egui::CentralPanel",
        ),
    ] {
        rejected(&changed_render(from, to))?;
    }
    rejected(&format!(
        "{}\nfn unknown() {{ opaque_ui(|root| root.show()); }}",
        real_render()
    ))?;
    Ok(())
}

#[test]
fn p2_local_renderer_font_raster_definitions_stay_forbidden() -> syn::Result<()> {
    for extra in [
        "struct LocalRenderer;",
        "struct FontCache;",
        "fn rasterize() {}",
        "type GlyphRaster = ();",
        "trait FontBackend {}",
        "enum LocalPaint { Pixel }",
    ] {
        rejected(&format!("{}\n{extra}", real_render()))?;
    }
    Ok(())
}

include!("storybook_host_guard_real_driver_more_tests.rs");
