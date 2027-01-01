#![cfg(test)]

use super::super::{Scenario, TestResult, drive};
use crate::WorkspaceTabOutcome;
use std::path::{Path, PathBuf};

pub(super) fn submit_pair(
    scenario: &mut Scenario,
    tree: &egui::accesskit::TreeUpdate,
    navigation_first: bool,
    disk: &[(PathBuf, Vec<u8>)],
) -> TestResult {
    let b_path = scenario.path.with_file_name("b.md");
    let viewport = scenario.context.content_rect();
    let next = super::actions::request_for_button(tree, "Next tab", viewport)?;
    let unpin = super::actions::request_for_button(tree, "Unpin", viewport)?;
    let events = if navigation_first {
        vec![next, unpin]
    } else {
        vec![unpin, next]
    };
    drive(&scenario.context, &mut scenario.root, events)?;
    assert_queued_state(scenario, &b_path, disk)
}

fn assert_queued_state(
    scenario: &Scenario,
    b_path: &Path,
    disk: &[(PathBuf, Vec<u8>)],
) -> TestResult {
    let outcomes = scenario.log.drain();
    assert_expected_outcomes(&outcomes, b_path)?;
    assert_eq!(
        scenario.owner.borrow().pending_tab_selection(),
        Some(b_path)
    );
    assert!(scenario.owner.borrow().pending_tab_pin().is_none());
    super::setup::assert_prepared_layout(scenario)?;
    super::files::assert_unchanged(scenario, disk)
}

fn assert_expected_outcomes(outcomes: &[WorkspaceTabOutcome], b_path: &Path) -> TestResult {
    match outcomes {
        [
            WorkspaceTabOutcome::SelectionQueued(path),
            WorkspaceTabOutcome::Unchanged,
        ] if path == b_path => {}
        [
            WorkspaceTabOutcome::PinQueued(0),
            WorkspaceTabOutcome::SelectionQueued(path),
        ] if path == b_path => {}
        _ => return Err(format!("unexpected root callback outcomes: {outcomes:?}").into()),
    }
    Ok(())
}
