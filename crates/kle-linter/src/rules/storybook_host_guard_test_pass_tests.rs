use super::{rejected, scan};

#[path = "storybook_host_guard_test_pass_option_tests.rs"]
mod option_tests;

const SOURCE: &str = r#"#![cfg(test)]
use crate::search_navigation::rendered_root_tests::support::pass_results::PassResults;
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot;
fn render(context: &egui::Context, root: &mut EguiTextCommandSurfaceHostRoot, events: Vec<egui::Event>) {
    let mut frame = PassResults::default();
    let mut output = context.run_ui(input(events), |ui| {
        egui::CentralPanel::default().show(ui, |ui| frame.record(root.show(ui)));
    });
    output.textures_delta.clear();
    let frame = frame.finish(output.platform_output.num_completed_passes)?;
    Ok((frame, output))
}
"#;

#[test]
fn canonical_pass_sink_is_accepted() -> syn::Result<()> {
    assert!(scan("support/render.rs", SOURCE)?.is_empty());
    Ok(())
}

const MUTATIONS: &[(&str, &str)] = &[
    ("PassResults::default()", "Fake::default()"),
    ("PassResults::default()", "PassResults::new()"),
    ("frame.record(root.show(ui))", "other.record(root.show(ui))"),
    ("frame.record(root.show(ui))", "frame.save(root.show(ui))"),
    (
        "frame.record(root.show(ui))",
        "frame.record(other.show(ui))",
    ),
    (
        "frame.record(root.show(ui))",
        "frame.record(root.show(ui), root.show(ui))",
    ),
    (
        "frame.record(root.show(ui))",
        "{ helper(ui); frame.record(root.show(ui)); }",
    ),
    (
        "frame.record(root.show(ui))",
        "{ frame.record(root.show(ui)); root.show(ui); }",
    ),
    (
        "frame.record(root.show(ui))",
        "frame.record(helper(root.show(ui)))",
    ),
    ("frame.finish(", "other.finish("),
    ("frame.finish(", "frame.complete("),
    (
        "output.platform_output.num_completed_passes",
        "other.platform_output.num_completed_passes",
    ),
    (
        "output.platform_output.num_completed_passes",
        "output.platform_output.other",
    ),
    ("let mut frame =", "let frame = opaque(); let mut frame ="),
    (
        "let mut output =",
        "let output = opaque(); let mut output =",
    ),
    ("let mut frame =", "let egui = opaque(); let mut frame ="),
    ("let mut frame =", "let input = opaque(); let mut frame ="),
];

#[test]
fn pass_sink_mutations_are_rejected() -> syn::Result<()> {
    for &(from, to) in MUTATIONS {
        assert_eq!(SOURCE.matches(from).count(), 1);
        rejected(&SOURCE.replacen(from, to, 1))?;
    }
    Ok(())
}

#[test]
fn sink_origin_is_closed() -> syn::Result<()> {
    rejected(&SOURCE.replace("support::pass_results::PassResults", "other::PassResults"))?;
    rejected(&format!("{SOURCE}\nstruct PassResults;"))?;
    rejected(&SOURCE.replace(
        "let mut frame =",
        "let PassResults = opaque(); let mut frame =",
    ))?;
    Ok(())
}

#[test]
fn escape_input_is_allowed_without_other_keys() -> syn::Result<()> {
    let key = "#![cfg(test)]\nfn f() { let _ = egui::Key::Escape; }";
    let event = r#"#![cfg(test)]
fn f() {
    let _ = egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
}
"#;
    assert!(scan("key.rs", key)?.is_empty());
    assert!(scan("event.rs", event)?.is_empty());
    rejected("#![cfg(test)]\nfn f() { let _ = egui::Key::Enter; }")?;
    Ok(())
}
