#![cfg(test)]

use super::super::effect;
use super::{Fixture, TestResult, evidence, input, state, tab_receipts};
use kle_storybook_host::{TabReorderReceipt, WorkspaceReportSeverity};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const STATE_FILE_COUNT: usize = 3;

#[test]
fn storybook_actual_ungrouped_same_slot_tab_drag_is_noop_without_save() -> TestResult {
    let mut fixture = state::fixture(false)?;
    assert!(
        fixture
            .owner
            .try_borrow()?
            .view()
            .groups
            .groups()
            .is_empty()
    );
    let timestamp = UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    let saved_paths = mark_saved_paths(&fixture, timestamp)?;
    let unchanged = fixture.capture()?;
    let before = tab_receipts(&fixture.host);

    let release = input::drag_to_leading_boundary(&mut fixture)?;
    input::assert_tabs(&release, false)?;
    assert_eq!(fixture.capture()?, unchanged);
    fixture.host.input_events(Vec::new())?;
    assert_eq!(fixture.capture()?, unchanged);
    for path in saved_paths {
        assert_eq!(fs::metadata(&path)?.modified()?, timestamp, "{path:?}");
    }

    assert_no_reorder(&fixture.host, before)
}

fn mark_saved_paths(
    fixture: &Fixture,
    timestamp: SystemTime,
) -> TestResult<[PathBuf; STATE_FILE_COUNT]> {
    let config = fixture.root.join(".kle-demo");
    let paths = [
        config.join("settings.json"),
        config.join("global.json"),
        evidence::saved_session_path(fixture)?,
    ];
    for path in &paths {
        mark_before_drag(path, timestamp)?;
    }
    Ok(paths)
}

fn assert_no_reorder(host: &crate::host_types::StorybookHost, before: usize) -> TestResult {
    let reports = effect::tab_reports(host, before);
    let [(_, started), (_, dropped)] = reports.as_slice() else {
        return Err("expected drag start and a drop with no queued or applied reorder".into());
    };
    assert!(matches!(
        started.tab_reorder(),
        Some(TabReorderReceipt::Started)
    ));
    assert!(dropped.tab_reorder().is_none());
    assert_eq!(dropped.severity(), WorkspaceReportSeverity::Observed);
    Ok(())
}

fn mark_before_drag(path: &Path, timestamp: SystemTime) -> TestResult {
    fs::OpenOptions::new()
        .write(true)
        .open(path)?
        .set_times(fs::FileTimes::new().set_modified(timestamp))?;
    assert_eq!(fs::metadata(path)?.modified()?, timestamp);
    Ok(())
}
