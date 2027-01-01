#![cfg(test)]

use super::{CONTROLS, Scenario, TestResult, unique_center};
use crate::GroupLifecycleAction as Action;
use egui::accesskit::Role;

#[path = "external_attribute/rename.rs"]
mod rename;

#[test]
fn external_rename_replaces_focused_popup_draft_before_more_input() -> TestResult {
    rename::run_external_rename_replaces_draft()
}

#[test]
fn external_recolor_keeps_open_popup_controls() -> TestResult {
    let mut scenario = Scenario::new()?;
    let popup = scenario.open_header("Group")?;
    assert_controls(&popup)?;
    let operation = scenario
        .owner
        .borrow_mut()
        .apply_group_lifecycle(Action::Recolor {
            id: "g".into(),
            color_hex: "#D94A4A".into(),
        })?;
    operation.binding_epoch?;
    assert!(!operation.outcome?.has_failed());
    scenario.log.drain();

    let refreshed = scenario.refresh()?;
    assert_controls(&refreshed)?;
    assert!(scenario.log.drain().is_empty());
    Ok(())
}

fn assert_controls(output: &egui::FullOutput) -> TestResult {
    for label in CONTROLS {
        unique_center(output, label, Role::Button)?;
    }
    Ok(())
}
