use super::scan_host_source;
use std::io;

const ALLOWED_ALIAS: &str = r#"
#![cfg(test)]
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot as TestRoot;
fn draw(context: &egui::Context, root: &mut TestRoot) {
    let mut frame = None;
    context.run_ui(Default::default(), |outer| {
        egui::CentralPanel::default().show(outer, |inner| frame = Some(root.show(inner)));
    });
}
"#;

#[test]
fn test_driver_resolves_kuc_root_imports_not_type_names() -> io::Result<()> {
    let (_, violations) = scan_host_source(ALLOWED_ALIAS)?;
    assert!(
        violations.is_empty(),
        "valid KUC alias rejected: {violations:?}"
    );
    for source in [
        "#![cfg(test)]\nstruct EguiTextCommandSurfaceHostRoot;\nfn draw(root: &mut EguiTextCommandSurfaceHostRoot) { root.show(); }",
        "#![cfg(test)]\nuse other_module::EguiTextCommandSurfaceHostRoot;\nfn draw(root: &mut EguiTextCommandSurfaceHostRoot) { root.show(); }",
        "#![cfg(test)]\nuse katana_ui_core::other_module::EguiTextCommandSurfaceHostRoot as TestRoot;\nfn draw(root: &mut TestRoot) { root.show(); }",
        "#![cfg(test)]\nuse katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot as TestRoot;\nuse other_module::OtherRoot as TestRoot;\nfn draw(root: &mut TestRoot) { root.show(); }",
        "#![cfg(test)]\nuse katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot as TestRoot;\nfn outer(root: &mut TestRoot) { fn inner(root: &mut FakeRoot) { root.show(); } }",
        "#![cfg(test)]\nuse katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot as TestRoot;\nmod inner { use other_module::OtherRoot as TestRoot; fn draw(root: &mut TestRoot) { root.show(); } }",
    ] {
        let (_, violations) = scan_host_source(source)?;
        assert!(
            violations
                .iter()
                .any(|finding| finding.rule == "storybook-host-ui-duplication")
        );
    }
    Ok(())
}

#[test]
fn test_driver_requires_exact_file_cfg_test() -> io::Result<()> {
    for source in [
        "use egui::RawInput;",
        "#![cfg(any(test, feature = \"test-driver\"))]\nuse egui::RawInput;",
    ] {
        let (_, violations) = scan_host_source(source)?;
        assert!(
            violations
                .iter()
                .any(|finding| finding.rule == "storybook-host-ui-duplication")
        );
    }
    Ok(())
}

#[test]
fn test_driver_rejects_editor_widgets_and_non_root_show_calls() -> io::Result<()> {
    for source in [
        "#![cfg(test)]\nuse egui::Button;",
        "#![cfg(test)]\nuse egui::TextEdit;",
        "#![cfg(test)]\nuse egui::Label;",
        "#![cfg(test)]\nuse katana_ui_core::egui::button::Button;",
        "#![cfg(test)]\nuse katana_ui_core::egui::text_command_surface::CustomWidget;",
        "#![cfg(test)]\nuse epaint::Shape;",
        "#![cfg(test)]\nfn draw(ui: &mut egui::Ui) { ui.button(\"local\"); }",
        "#![cfg(test)]\nfn draw(ui: &mut egui::Ui) { ui.heading(\"local\"); }",
        "#![cfg(test)]\nfn draw(ui: &mut egui::Ui) { ui.label(\"local\"); }",
        "#![cfg(test)]\nfn draw(ui: &mut TestUi) { egui::CentralPanel::default().show(ui, |surface| surface.button(\"local\")); }",
        "#![cfg(test)]\nfn draw(panel: &mut LocalPanel) { panel.show(); }",
        "#![cfg(test)]\nfn draw(ui: &mut egui::Ui) { egui::CentralPanel.show(ui, |_| {}); }",
        "#![cfg(test)]\nstruct EguiTextCommandSurfaceHostRoot;\nfn draw(root: &mut EguiTextCommandSurfaceHostRoot) { root.show(); }",
        "#![cfg(test)]\nstruct Label;",
        "#![cfg(test)]\nstruct CommandButton;",
    ] {
        let (_, violations) = scan_host_source(source)?;
        assert!(
            violations
                .iter()
                .any(|finding| finding.rule == "storybook-host-ui-duplication")
        );
    }
    Ok(())
}

#[test]
fn test_driver_accepts_root_keyboard_input_and_ax_observation() -> io::Result<()> {
    let source = r#"
#![cfg(test)]
use egui::{Event as InputEvent, Key as InputKey, Modifiers as InputModifiers};
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot as TestRoot;
fn drive(context: &egui::Context, root: &mut TestRoot) {
    let modifiers = InputModifiers { command: true, ..Default::default() };
    let mut input = egui::RawInput::default();
    input.events.push(InputEvent::Key { key: InputKey::A, physical_key: None, pressed: true, repeat: false, modifiers });
    input.events.push(InputEvent::Key { key: InputKey::Backspace, physical_key: None, pressed: true, repeat: false, modifiers: InputModifiers::NONE });
    input.events.push(InputEvent::Text("name".into()));
    let mut frame = None;
    let output = context.run_ui(input, |outer| {
        egui::CentralPanel::default().show(outer, |inner| frame = Some(root.show(inner)));
    });
    let tree = output.platform_output.accesskit_update.unwrap();
    let editor = &tree.nodes[0].1;
    assert_eq!(editor.role(), egui::accesskit::Role::TextInput);
    assert_eq!(editor.value(), Some("name"));
}
"#;
    let (_, violations) = scan_host_source(source)?;
    assert!(
        violations.is_empty(),
        "keyboard driver rejected: {violations:?}"
    );
    Ok(())
}

#[test]
fn test_driver_keyboard_allowlist_does_not_admit_ui_apis() -> io::Result<()> {
    for source in [
        "#![cfg(test)]\nuse egui::Button as InputEvent;",
        "#![cfg(test)]\nuse egui::TextEdit as InputKey;",
        "#![cfg(test)]\nuse egui::Painter as InputModifiers;",
        "#![cfg(test)]\nuse egui::FontDefinitions as Fonts;",
        "#![cfg(test)]\nuse epaint::Shape as RenderShape;",
        "#![cfg(test)]\nuse egui::Key as InputKey; fn f() { let _ = InputKey::Enter; }",
        "#![cfg(test)]\nuse egui::Event as InputEvent; fn f() { let _ = InputEvent::Copy; }",
        "#![cfg(test)]\nfn f(ui: &mut egui::Ui) { ui.painter(); ui.fonts(|_| ()); }",
    ] {
        let (_, violations) = scan_host_source(source)?;
        assert!(
            violations
                .iter()
                .any(|finding| finding.rule == "storybook-host-ui-duplication"),
            "forbidden API accepted: {source}"
        );
    }
    Ok(())
}

#[test]
fn test_driver_accepts_actual_retained_rename_keyboard_and_ax() -> io::Result<()> {
    let source = include_str!(
        "../../../../tools/kle-storybook-host/src/workspace_owner/projection/tabs/tests/retained_rename.rs"
    );
    for required in [
        "egui::Event::Key",
        "egui::Key::A",
        "egui::Key::Backspace",
        "egui::Modifiers::NONE",
        "egui::Event::Text",
        "egui::accesskit::Role::TextInput",
        "editor.value()",
    ] {
        assert!(
            source.contains(required),
            "missing actual scenario: {required}"
        );
    }
    let file = syn::parse_file(source).map_err(io::Error::other)?;
    assert!(super::super::test_driver::is_strict_test_driver_file(&file));
    let (_, violations) = scan_host_source(source)?;
    assert!(
        violations.is_empty(),
        "retained rename rejected: {violations:?}"
    );
    Ok(())
}
