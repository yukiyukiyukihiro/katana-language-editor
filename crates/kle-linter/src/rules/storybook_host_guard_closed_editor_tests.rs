use super::scan_host_source;
use std::io;

#[path = "storybook_host_guard_closed_editor_tests/mutations.rs"]
mod mutations;

const CLOSED: &str = r#"
#![cfg(test)]
use egui::{Context, Event, FullOutput};
use crate::LeaseProvider;
use crate::search_navigation::rendered_root_tests::support::transport::Dispatch;
use crate::host_history::owner::tests::root_tests::idle_editor::passes::ClosedPasses;
use katana_language_editor_egui::EguiTextCommandSurfaceEditor;
fn render(context: &Context, editor: &mut EguiTextCommandSurfaceEditor<LeaseProvider>,
    dispatch: &mut Dispatch, events: Vec<Event>) -> TestResult<(Pass, FullOutput)> {
    let mut frame = ClosedPasses::new();
    let mut output = context.run_ui(input(events), |outer| {
        egui::CentralPanel::default().show(outer, |inner| {
            frame.record(editor.ui_selection_before_input(), editor.show_with_closed_frame(inner, dispatch));
        });
    });
    output.textures_delta.clear();
    let frame = frame.finish(output.platform_output.num_completed_passes)?;
    Ok((frame, output))
}
"#;

#[test]
fn strict_driver_accepts_exact_closed_editor_and_all_pass_sink() -> io::Result<()> {
    accepted(CLOSED)
}

#[test]
fn strict_driver_accepts_closed_editor_canonical_import_alias() -> io::Result<()> {
    accepted(CLOSED)?;
    let changed = mutation(
        "use katana_language_editor_egui::EguiTextCommandSurfaceEditor;",
        "use katana_language_editor_egui::EguiTextCommandSurfaceEditor as Editor;",
        1,
    );
    assert_eq!(
        changed
            .matches("&mut EguiTextCommandSurfaceEditor<")
            .count(),
        1
    );
    let aliased = changed.replace("&mut EguiTextCommandSurfaceEditor<", "&mut Editor<");
    assert_ne!(aliased, changed);
    accepted(&aliased)
}

#[test]
fn strict_driver_accepts_actual_idle_editor_fixture_sources() -> io::Result<()> {
    accepted(CLOSED)?;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fixture = root.join("tools/kle-storybook-host/src/host_history/owner/root_tests");
    for name in [
        "idle.rs",
        "idle_editor.rs",
        "idle_completion_probe.rs",
        "idle_editor/render.rs",
        "idle_editor/passes.rs",
    ] {
        accepted(&std::fs::read_to_string(fixture.join(name))?)?;
    }
    Ok(())
}

#[test]
fn strict_closed_editor_rejects_unmarked_production_rendering() -> io::Result<()> {
    accepted(CLOSED)?;
    let changed = mutation("#![cfg(test)]", "", 1);
    let (_, violations) = scan_host_source(&changed)?;
    assert!(violations.iter().any(|finding| {
        finding.rule == "storybook-host-ui-duplication"
            && finding
                .message
                .contains("must delegate UI/rendering to KUC")
    }));
    Ok(())
}

#[test]
fn strict_driver_rejects_closed_editor_function_reference_escape() -> io::Result<()> {
    for extra in [
        "fn rogue() { let f = EguiTextCommandSurfaceEditor::<LeaseProvider>::show_with_closed_frame; }",
        "fn rogue() { transfer(EguiTextCommandSurfaceEditor::<LeaseProvider>::show_with_closed_frame); }",
        "use katana_language_editor_egui::EguiTextCommandSurfaceEditor::show_with_closed_frame as draw;",
        "fn rogue() { <EguiTextCommandSurfaceEditor<LeaseProvider>>::show_with_closed_frame(e, u, d); }",
    ] {
        accepted(CLOSED)?;
        assert!(!extra.is_empty());
        assert_eq!(CLOSED.matches(extra).count(), 0);
        let changed = format!("{CLOSED}\n{extra}");
        assert_ne!(changed, CLOSED);
        assert_eq!(changed.matches(extra).count(), 1);
        let (_, violations) = scan_host_source(&changed)?;
        assert!(
            violations
                .iter()
                .any(|v| v.rule == "storybook-host-ui-duplication"
                    && v.message.contains("unscoped adapter rendering reference"))
        );
    }
    Ok(())
}

fn accepted(source: &str) -> io::Result<()> {
    let (_, violations) = scan_host_source(source)?;
    assert!(
        violations.is_empty(),
        "closed-editor positive rejected: {violations:?}"
    );
    Ok(())
}

fn mutation(old: &str, replacement: &str, population: usize) -> String {
    assert_eq!(
        CLOSED.matches(old).count(),
        population,
        "declared mutation population"
    );
    let changed = CLOSED.replace(old, replacement);
    assert_ne!(changed, CLOSED);
    changed
}

fn rejected(old: &str, replacement: &str) -> io::Result<()> {
    accepted(CLOSED)?;
    let changed = mutation(old, replacement, 1);
    let (_, violations) = scan_host_source(&changed)?;
    assert!(
        violations
            .iter()
            .any(|v| v.rule == "storybook-host-ui-duplication"
                && v.message.contains("widget or unknown UI path is forbidden")),
        "invalid closed driver accepted: {changed}"
    );
    Ok(())
}
