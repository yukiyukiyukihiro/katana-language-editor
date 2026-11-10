#![cfg(test)]

use super::{Scenario, TestResult, click, read_saved, unique_center};
use crate::workspace_owner::tests::fixture::Fixture;
use crate::{ActiveDocumentView, GroupLifecycleAction, TextTabGroups, WorkspaceTabOutcome};
use egui::accesskit::Role;
use serde_json::Value;
use std::path::{Path, PathBuf};

#[test]
fn closing_the_last_group_restores_in_reverse_tab_order_without_recreating_group() -> TestResult {
    let (mut scenario, paths) = close_last_group()?;
    assert_closed(&scenario, &paths)?;
    scenario.refresh()?;
    for (index, path) in paths.iter().rev().enumerate() {
        restore_next(&mut scenario, path, index + 1)?;
    }
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    let before = read_saved(&scenario)?;
    advance_restore(&mut scenario)?;
    assert!(matches!(
        scenario.log.drain().as_slice(),
        [WorkspaceTabOutcome::Restore(operation)]
            if operation.binding_epoch.is_ok() && operation.outcome.is_none()
    ));
    assert_eq!(read_saved(&scenario)?, before);
    Ok(())
}

fn close_last_group() -> TestResult<(Scenario, [PathBuf; 3])> {
    let (fixture, paths) = grouped_fixture()?;
    let mut scenario = Scenario::from_fixture(fixture)?;
    let menu = scenario.open_header("Group")?;
    let point = unique_center(&menu, "Close Group", Role::Button)?;
    click(
        &scenario.context,
        &mut scenario.root,
        point,
        egui::PointerButton::Primary,
    )?;
    assert_eq!(scenario.owner.borrow().view().documents.len(), paths.len());
    assert!(scenario.provider.advance_workspace_update()?);
    assert!(matches!(scenario.log.drain().as_slice(),
        [WorkspaceTabOutcome::GroupQueued(GroupLifecycleAction::Close { id }),
         WorkspaceTabOutcome::Group(operation)]
        if id == "g" && operation.binding_epoch.is_ok()
            && operation.outcome.as_ref().is_ok_and(|report| !report.has_failed())
    ));
    Ok((scenario, paths))
}

fn grouped_fixture() -> TestResult<(Fixture, [PathBuf; 3])> {
    let mut fixture = Fixture::new(Some(0), true)?;
    let [a, middle, b, ..] = &fixture.paths;
    std::fs::write(middle, "restorable unloaded tab\n")?;
    let paths = [a.clone(), middle.clone(), b.clone()];
    let mut groups = fixture.owner.context.groups.groups().to_vec();
    let group = groups.first_mut().ok_or("fixture group missing")?;
    group.members = paths
        .iter()
        .map(|path| path.to_string_lossy().into())
        .collect();
    fixture.owner.context.groups = TextTabGroups::new(groups);
    Ok((fixture, paths))
}

fn assert_closed(scenario: &Scenario, paths: &[PathBuf]) -> TestResult {
    let owner = scenario.owner.borrow();
    let view = owner.view();
    assert_eq!(view.active, ActiveDocumentView::None);
    assert_eq!(view.raw_active_index, None);
    assert!(view.documents.is_empty());
    assert!(view.groups.groups().is_empty());
    let history = owner.coordinator.registry_for_owner().recently_closed();
    assert!(history.eq(paths.iter().map(|path| (path.as_path(), false))));
    let saved = read_saved(scenario)?;
    assert_eq!(saved["tabs"], Value::Array(Vec::new()));
    assert_eq!(saved["active_path"], Value::Null);
    assert_eq!(saved["groups"], Value::Array(Vec::new()));
    Ok(())
}

fn advance_restore(scenario: &mut Scenario) -> TestResult {
    let before = read_saved(scenario)?;
    scenario.owner.borrow_mut().queue_tab_restore();
    assert!(scenario.owner.borrow().pending_tab_restore());
    assert_eq!(read_saved(scenario)?, before);
    assert!(scenario.provider.advance_workspace_update()?);
    assert!(!scenario.provider.advance_workspace_update()?);
    Ok(())
}

fn restore_next(scenario: &mut Scenario, expected: &Path, count: usize) -> TestResult {
    advance_restore(scenario)?;
    assert!(matches!(
        scenario.log.drain().as_slice(),
        [WorkspaceTabOutcome::Restore(operation)] if operation.binding_epoch.is_ok()
            && operation.outcome.as_ref().is_some_and(|report| report.path == expected
                && report.final_save.as_ref().is_ok_and(|save| !save.has_failed()))
    ));
    assert_restored_document(scenario, expected, count)?;
    let saved = read_saved(scenario)?;
    assert_eq!(saved["groups"], Value::Array(Vec::new()));
    assert_eq!(saved["active_path"], serde_json::to_value(expected)?);
    assert_eq!(saved["tabs"].as_array().map(Vec::len), Some(count));
    let name = expected
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("fixture filename missing")?;
    unique_center(&scenario.refresh()?, name, Role::Label)?;
    Ok(())
}

fn assert_restored_document(scenario: &Scenario, expected: &Path, count: usize) -> TestResult {
    let owner = scenario.owner.borrow();
    let view = owner.view();
    let ActiveDocumentView::Text { path, state } = view.active else {
        return Err("restored document is not active text".into());
    };
    assert_eq!(path, expected);
    assert_eq!(state.text.as_bytes(), std::fs::read(expected)?);
    assert!(!state.dirty);
    assert_eq!(view.documents.len(), count);
    assert!(view.groups.groups().is_empty());
    Ok(())
}
