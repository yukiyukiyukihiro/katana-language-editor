#![cfg(test)]

use super::{InputDriver, Scenario, TestResult, drive, unique_center};
use crate::workspace_owner::tests::fixture::Fixture;
use crate::{TextReorderOutcome, TextTabGroup, TextTabGroups, WorkspaceTabOutcome};
use egui::accesskit::Role;

#[test]
fn public_root_drag_transfers_tab_between_open_groups_and_persists_membership() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let source = fixture.paths[0].to_string_lossy().into_owned();
    let target_first = fixture.paths[1].to_string_lossy().into_owned();
    let target = fixture.paths[2].to_string_lossy().into_owned();
    std::fs::write(&fixture.paths[1], b"group transfer target\n")?;
    let source_group = group("source", "Source", "#112233", vec![source.clone()]);
    let mut target_group = group("target", "Target", "#445566", vec![target_first, target]);
    fixture.owner.context.groups = TextTabGroups::new(vec![source_group, target_group.clone()]);

    let mut scenario = Scenario::from_fixture(fixture)?;
    drag_into_target(&mut scenario)?;
    assert_applied_once(&mut scenario)?;
    target_group.members.push(source);
    assert_saved_group(&scenario, target_group)?;
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    assert_restarted_transfer(scenario)?;
    Ok(())
}

fn assert_restarted_transfer(scenario: Scenario) -> TestResult {
    let expected = scenario.owner.borrow().view().groups.groups().to_vec();
    let active_path = scenario.path.clone();
    let Scenario {
        _directory: directory,
        path,
        bytes,
        owner,
        provider,
        root,
        ..
    } = scenario;
    drop((root, provider, owner));
    let workspace_root = path.parent().ok_or("fixture root missing")?;
    let restarted = super::super::restart::restore_from_saved_session(workspace_root)?;
    assert_eq!(restarted.owner.view().groups.groups(), expected);
    assert_eq!(restarted.owner.view().groups.groups().len(), 1);
    assert!(matches!(
        restarted.owner.view().active,
        crate::ActiveDocumentView::Text { ref path, .. } if path == &active_path
    ));
    assert_eq!(std::fs::read(&path)?, bytes);
    drop(directory);
    Ok(())
}

fn group(id: &str, name: &str, color_hex: &str, members: Vec<String>) -> TextTabGroup {
    TextTabGroup {
        id: id.into(),
        name: name.into(),
        color_hex: color_hex.into(),
        collapsed: false,
        members,
    }
}

fn drag_into_target(scenario: &mut Scenario) -> TestResult {
    let initial = drive(&scenario.context, &mut scenario.root, Vec::new())?;
    let source = unique_center(&initial, "a.md", Role::Label)?;
    let tree = InputDriver::tree(&initial)?;
    let left = InputDriver::label_bounds(tree, "missing.md")?;
    let right = InputDriver::label_bounds(tree, "b.md")?;
    let mut target = source;
    target.x = ((left.x1 + right.x0) / 2.0) as f32;
    InputDriver::move_to(scenario, source, target, None)?;
    InputDriver::primary_pointer(scenario, target, false)
}

fn assert_applied_once(scenario: &mut Scenario) -> TestResult {
    let queued = scenario.log.drain();
    assert!(
        matches!(
            queued.as_slice(),
            [
                WorkspaceTabOutcome::DragStarted,
                WorkspaceTabOutcome::ReorderQueued
            ]
        ),
        "unexpected actual drag outcomes: {queued:?}"
    );
    assert!(scenario.provider.advance_workspace_update()?);
    let applied = scenario.log.drain();
    assert_eq!(applied.len(), 1, "{applied:?}");
    let Some(WorkspaceTabOutcome::ReorderReport(operation)) = applied.into_iter().next() else {
        return Err("expected one group-transfer report".into());
    };
    operation.binding_epoch?;
    let report = operation.outcome?;
    assert_eq!(report.model_outcome, TextReorderOutcome::MoveProcessed);
    assert!(!report.persistence?.has_failed());
    Ok(())
}

fn assert_saved_group(scenario: &Scenario, expected: TextTabGroup) -> TestResult {
    let owner = scenario.owner.borrow();
    assert_eq!(
        owner.view().groups.groups(),
        std::slice::from_ref(&expected)
    );
    let root = owner
        .context
        .workspace
        .root
        .as_deref()
        .ok_or("workspace root missing")?;
    let state_path = owner.context.store.workspace_state_path(root)?;
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(state_path)?)?;
    assert_eq!(saved["groups"], serde_json::to_value([expected])?);
    Ok(())
}
