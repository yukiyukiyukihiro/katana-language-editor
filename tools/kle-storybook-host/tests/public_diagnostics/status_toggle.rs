use super::{RULE_ID, RetainedDiagnostics, SOURCE, TestResult, accesskit_click};
use katana_markdown_linter::{LintOptions, MarkdownLinter};
use katana_ui_core::{
    egui::text_command_surface::StatusDiagnosticsProjectionLease,
    molecule::{StatusBar, StatusBarEvent, StatusBarMode, StatusBarSegment},
};
use std::fs;

const SEGMENT_ID: &str = "diagnostic-count";

#[test]
fn diagnostic_status_count_click_forwards_one_opaque_segment_id() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    fs::write(&path, SOURCE)?;
    let diagnostics = MarkdownLinter::lint(&fs::read_to_string(&path)?, &LintOptions::default())?;
    let count = diagnostics
        .iter()
        .filter(|entry| entry.rule_id == RULE_ID)
        .count();
    assert_eq!(count, 1);

    let label = format!("問題 {count} 件");
    let segment = StatusBarSegment::new(SEGMENT_ID, &label).interactive(true);
    let status = StatusBar::new("文書の状態")
        .mode(StatusBarMode::MultiSegment)
        .segment(segment);
    let mut root = RetainedDiagnostics::with_status_diagnostics(
        StatusDiagnosticsProjectionLease::new().with_status_bar(status),
    )?;
    let control = root.target(&label)?;
    root.frame(vec![accesskit_click(control)])?;
    root.frame(Vec::new())?;

    assert_eq!(
        root.dispatch.status_bar,
        [StatusBarEvent::SegmentPressed {
            id: SEGMENT_ID.into()
        }]
    );
    assert_eq!(fs::read_to_string(path)?, SOURCE);
    Ok(())
}
