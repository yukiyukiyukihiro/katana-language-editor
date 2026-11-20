use super::scan_host_source;
use std::io;

const OBSERVATION: &str = r#"
#![cfg(test)]
use katana_ui_core::egui::text_command_surface::{
    KucUiSelectionObservation, KucUiSelectionSnapshot, KucUiSelectionPhase,
};
fn observe(before: &KucUiSelectionObservation, after: &KucUiSelectionObservation,
    snapshot: &KucUiSelectionSnapshot) {
    assert_eq!(before.phase(), KucUiSelectionPhase::BeforeInput);
    assert_eq!(after.phase(), KucUiSelectionPhase::AfterInput);
    assert_eq!(before.frame_number(), after.frame_number());
    assert_eq!(before.snapshot(), Some(snapshot));
}
"#;

#[test]
fn strict_driver_accepts_canonical_selection_observation_and_phases() -> io::Result<()> {
    accepted(OBSERVATION)?;
    /* WHY: production Hostも観測DTOを読む。描画driverの例外とは区別する。 */
    assert_eq!(OBSERVATION.matches("#![cfg(test)]").count(), 1);
    let production = OBSERVATION.replace("#![cfg(test)]", "");
    assert_ne!(production, OBSERVATION);
    accepted(&production)
}

#[test]
fn strict_driver_accepts_actual_snapshot_seed_source() -> io::Result<()> {
    accepted(OBSERVATION)?;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source = std::fs::read_to_string(root.join(
        "tools/kle-storybook-host/src/host_history/owner/root_tests/idle_completion_probe.rs",
    ))?;
    assert!(source.contains("ui: KucUiSelectionSnapshot"));
    accepted(&source)
}

const NONCANONICAL: &[(&str, &str)] = &[
    ("katana_ui_core::egui", "foreign::egui"),
    ("text_command_surface", "other_surface"),
    (
        "KucUiSelectionPhase::BeforeInput",
        "KucUiSelectionPhase::Unknown",
    ),
    (
        "KucUiSelectionPhase::AfterInput",
        "KucUiSelectionPhase::AfterInput::escape",
    ),
    ("KucUiSelectionSnapshot,", "KucUiSelectionSnapshot::new,"),
    (
        "    KucUiSelectionObservation,",
        "    KucUiSelectionObservation::forged,",
    ),
    (
        "KucUiSelectionSnapshot,",
        "Painter as KucUiSelectionSnapshot,",
    ),
    (
        "    KucUiSelectionObservation,",
        "    Painter as KucUiSelectionObservation,",
    ),
    ("KucUiSelectionPhase,", "Painter as KucUiSelectionPhase,"),
];

#[test]
fn strict_driver_rejects_noncanonical_selection_paths_and_members() -> io::Result<()> {
    for &(old, new) in NONCANONICAL {
        accepted(OBSERVATION)?;
        assert_eq!(
            OBSERVATION.matches(old).count(),
            1,
            "mutation target: {old}"
        );
        let changed = OBSERVATION.replace(old, new);
        assert_ne!(changed, OBSERVATION);
        rejected(&changed)?;
    }
    Ok(())
}

#[test]
fn strict_driver_keeps_selection_widget_and_render_escape_rejections() -> io::Result<()> {
    for extra in [
        "use egui::widgets::Button as KucUiSelectionSnapshot;",
        "fn rogue(ui: &mut egui::Ui) { ui.label(\"rogue\"); }",
        "fn rogue() { let draw = katana_language_editor_egui::EguiTextCommandSurfaceEditor::<LeaseProvider>::show_with_closed_frame; }",
    ] {
        accepted(OBSERVATION)?;
        assert!(!OBSERVATION.contains(extra));
        rejected(&format!("{OBSERVATION}\n{extra}"))?;
    }
    Ok(())
}

fn accepted(source: &str) -> io::Result<()> {
    let (_, violations) = scan_host_source(source)?;
    assert!(
        violations.is_empty(),
        "selection positive rejected: {violations:?}"
    );
    Ok(())
}

fn rejected(source: &str) -> io::Result<()> {
    let (_, violations) = scan_host_source(source)?;
    assert!(
        violations
            .iter()
            .any(|finding| finding.rule == "storybook-host-ui-duplication"),
        "noncanonical selection API accepted: {source}"
    );
    Ok(())
}
