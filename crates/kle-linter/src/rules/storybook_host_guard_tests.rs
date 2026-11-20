use super::check;
use crate::workspace::WorkspaceModel;
use std::fs;
use std::io;
use std::path::PathBuf;
#[path = "storybook_host_guard_component_tests.rs"]
mod component_tests;
#[path = "storybook_host_guard_test_policy_api_tests.rs"]
mod test_policy_api_tests;

const FORBIDDEN_WIDGETS: &str = r#"
use r#egui as g;
use egui::Button as DirectButton;
use ::wrapper::r#egui::TextEdit as NestedTextEdit;
fn draw(ui: &mut g::Ui) { ui.button("duplicate"); ui.label("duplicate"); }
fn direct_widget() -> DirectButton { DirectButton::new("duplicate") }
fn nested_widget() -> NestedTextEdit { NestedTextEdit::new("duplicate") }
struct FontId;
struct LocalRenderer;
fn hit_test() {}
fn rasterize() {}
"#;
const FORBIDDEN_BACKENDS: &str = r#"
use ::wrapper::r#tiny_skia::Path;
use r#fontdb as fonts;
use resvg::Tree;
use swash::Font;
use fontdue::Font;
use rustybuzz::Face;
"#;
const ALLOWED_TEST_DRIVER: &str = r#"
#![cfg(test)]
use egui::{accesskit::{Node, Role, TreeUpdate}, Context, Event, FullOutput, Pos2, RawInput, Rect, Vec2};
use katana_ui_core::egui::text_command_surface::{EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame};
fn drive(context: &Context, root: &mut EguiTextCommandSurfaceHostRoot, events: Vec<Event>) -> FullOutput {
    let mut frame: Option<EguiTextCommandSurfaceHostRootFrame> = None;
    let mut output = context.run_ui(input(events), |ui| {
        egui::CentralPanel::default().show(ui, |ui| frame = Some(root.show(ui)));
    });
    output.textures_delta.clear();
    output
}
fn input(events: Vec<Event>) -> RawInput {
    RawInput { events, ..Default::default() }
}
fn observe(output: FullOutput) -> Option<TreeUpdate> {
    output.platform_output.accesskit_update.take()
}
fn geometry() -> Rect { Rect::from_min_size(Pos2::ZERO, Vec2::ZERO) }
fn observe_node(node: &egui::accesskit::Node) { let _ = (node.role(), node.label(), node.bounds()); }
fn observe_gutter_button(node: &Node) { let _ = node.role() == Role::Button; }
fn primary_pointer_button() { let _ = egui::PointerButton::Primary; }
"#;

#[test]
fn independent_storybook_host_role_rejects_egui_widgets_fonts_raster_and_renderers()
-> io::Result<()> {
    let (_, violations) = scan_host_source(FORBIDDEN_WIDGETS)?;
    assert!(
        violations
            .iter()
            .any(|violation| violation.rule == "storybook-host-ui-duplication"),
        "the independent-storybook-host role was not applied"
    );
    assert!(
        violations.len() >= 6,
        "missing UI guard findings: {violations:?}"
    );
    Ok(())
}

#[test]
fn independent_storybook_host_role_rejects_nested_raw_font_and_raster_crates() -> io::Result<()> {
    let (_, violations) = scan_host_source(FORBIDDEN_BACKENDS)?;
    assert!(
        violations.len() >= 6,
        "missing dependency findings: {violations:?}"
    );
    Ok(())
}

#[test]
fn independent_storybook_host_test_driver_allows_only_the_kuc_root_input_surface() -> io::Result<()>
{
    let (_, violations) = scan_host_source(ALLOWED_TEST_DRIVER)?;
    assert!(
        violations.is_empty(),
        "unexpected test driver findings: {violations:?}"
    );
    Ok(())
}

#[test]
fn independent_storybook_host_guard_does_not_scan_the_legacy_storybook_role() -> io::Result<()> {
    let fixture = Fixture::new()?;
    fixture.write(
        "tools/kle-storybook/src/main.rs",
        "struct LocalRenderer; fn render() {}",
    )?;
    let workspace =
        WorkspaceModel::load(&fixture.root).map_err(|error| io::Error::other(error.to_string()))?;
    assert!(check(&workspace).is_empty());
    Ok(())
}

fn scan_host_source(source: &str) -> io::Result<(usize, Vec<crate::diagnostics::Violation>)> {
    let fixture = Fixture::new()?;
    fixture.write("tools/kle-storybook-host/src/main.rs", source)?;
    let workspace =
        WorkspaceModel::load(&fixture.root).map_err(|error| io::Error::other(error.to_string()))?;
    Ok((workspace.rust_files().len(), check(&workspace)))
}

struct Fixture {
    root: PathBuf,
    owned: PathBuf,
}

impl Fixture {
    fn new() -> io::Result<Self> {
        let owned = reserve()?;
        Ok(Self {
            root: owned.join("workspace"),
            owned,
        })
    }

    fn write(&self, relative: &str, source: &str) -> io::Result<()> {
        let path = self.root.join(relative);
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "fixture parent missing"))?;
        fs::create_dir_all(parent)?;
        fs::write(path, source)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.owned);
    }
}

fn reserve() -> io::Result<PathBuf> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |value| value.as_nanos());
    for attempt in 0..100 {
        let path = std::env::temp_dir().join(format!(
            "kle-storybook-host-{}-{stamp}-{attempt}",
            std::process::id()
        ));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "fixture path collision",
    ))
}

#[path = "storybook_host_guard_origin_tests.rs"]
mod origin_tests;
#[path = "storybook_host_guard_real_driver_tests.rs"]
mod real_driver_tests;
#[path = "storybook_host_guard_test_driver_tests.rs"]
mod test_driver_tests;

#[path = "storybook_host_guard_sealed_tests.rs"]
mod sealed_tests;

#[path = "storybook_host_guard_ime_completion_tests.rs"]
mod ime_completion;

#[path = "storybook_host_guard_closed_editor_tests.rs"]
mod closed_editor_tests;
