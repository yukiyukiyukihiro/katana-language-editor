#![cfg(test)]

use super::{InputDriver, Scenario, TestResult, drive};
use crate::workspace_owner::tests::fixture::Fixture;
use crate::{TextReorderOutcome, TextTabGroup, TextTabGroups, WorkspaceTabOutcome};
use egui::accesskit::Role;

const DRAG_EXCURSION: f32 = 40.0;
const LEFT_BOUNDARY_INSET: f32 = 4.0;

#[test]
fn public_root_drag_same_slot_ungroups_and_persists_once() -> TestResult {
    let mut scenario = grouped_scenario()?;
    let expected_paths = document_paths(&scenario);
    drag_back_to_leading_boundary(&mut scenario)?;
    assert_same_position_applied_once(&mut scenario)?;
    assert_ungrouped_state_persisted(&scenario, &expected_paths)?;
    assert_restarted(scenario, &expected_paths)
}

fn assert_same_position_applied_once(scenario: &mut Scenario) -> TestResult {
    let outcomes = scenario.log.drain();
    assert!(matches!(
        outcomes.as_slice(),
        [
            WorkspaceTabOutcome::DragStarted,
            WorkspaceTabOutcome::ReorderQueued
        ]
    ));
    assert!(scenario.provider.advance_workspace_update()?);
    let applied = scenario.log.drain();
    assert_eq!(applied.len(), 1, "{applied:?}");
    let Some(WorkspaceTabOutcome::ReorderReport(operation)) = applied.into_iter().next() else {
        return Err("expected one same-slot reorder report".into());
    };
    operation.binding_epoch?;
    let report = operation.outcome?;
    assert_eq!(
        report.model_outcome,
        TextReorderOutcome::SamePositionProcessed
    );
    assert!(!report.persistence?.has_failed());
    assert!(!scenario.provider.advance_workspace_update()?);
    assert!(scenario.log.drain().is_empty());
    Ok(())
}

fn assert_ungrouped_state_persisted(
    scenario: &Scenario,
    expected_paths: &[std::path::PathBuf],
) -> TestResult {
    assert_eq!(document_paths(scenario), expected_paths);
    let owner = scenario.owner.borrow();
    let view = owner.view();
    assert_eq!(view.raw_active_index, Some(0));
    assert!(view.groups.groups().is_empty());
    let path = &scenario.path;
    let workspace_root = path.parent().ok_or("fixture root missing")?;
    let state_path = owner.context.store.workspace_state_path(workspace_root)?;
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(state_path)?)?;
    assert_eq!(saved["groups"], serde_json::Value::Array(Vec::new()));
    assert_eq!(saved["active_path"], serde_json::to_value(path)?);
    assert_eq!(std::fs::read(path)?, scenario.bytes);
    Ok(())
}

fn assert_restarted(scenario: Scenario, expected_paths: &[std::path::PathBuf]) -> TestResult {
    let Scenario {
        _directory: directory,
        path,
        bytes,
        owner,
        provider,
        root,
        ..
    } = scenario;
    let workspace_root = path.parent().ok_or("fixture root missing")?;
    drop((root, provider, owner));
    let restarted = super::super::restart::restore_from_saved_session(workspace_root)?;
    let reopened = restarted.owner.view();
    let reopened_paths: Vec<_> = reopened
        .documents
        .iter()
        .map(|document| document.path.clone())
        .collect();
    assert_eq!(reopened_paths, expected_paths);
    assert!(reopened.groups.groups().is_empty());
    assert!(matches!(
        reopened.active,
        crate::ActiveDocumentView::Text { path: ref active, .. } if active == &path
    ));
    assert_eq!(std::fs::read(&path)?, bytes);
    drop(directory);
    Ok(())
}

fn grouped_scenario() -> TestResult<Scenario> {
    let mut fixture = Fixture::new(Some(0), false)?;
    std::fs::write(&fixture.paths[1], b"existing adjacent document\n")?;
    let first = fixture.paths[0].to_string_lossy().into_owned();
    fixture.owner.context.groups = TextTabGroups::new(vec![TextTabGroup {
        id: "leading-boundary".into(),
        name: "Leading boundary".into(),
        color_hex: "#112233".into(),
        collapsed: false,
        members: vec![first],
    }]);
    Scenario::from_fixture(fixture)
}

fn drag_back_to_leading_boundary(scenario: &mut Scenario) -> TestResult {
    let initial = drive(&scenario.context, &mut scenario.root, Vec::new())?;
    let bounds = label_bounds(InputDriver::tree(&initial)?, "a.md")?;
    let source = egui::Pos2::new(
        ((bounds.x0 + bounds.x1) / 2.0) as f32,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    );
    let target = egui::Pos2::new(
        bounds.x0 as f32 - LEFT_BOUNDARY_INSET,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    );
    drive(
        &scenario.context,
        &mut scenario.root,
        vec![egui::Event::PointerMoved(source)],
    )?;
    InputDriver::primary_pointer(scenario, source, true)?;
    let excursion = egui::Pos2::new(source.x + DRAG_EXCURSION, source.y);
    drive(
        &scenario.context,
        &mut scenario.root,
        vec![egui::Event::PointerMoved(excursion)],
    )?;
    drive(
        &scenario.context,
        &mut scenario.root,
        vec![egui::Event::PointerMoved(target)],
    )?;
    InputDriver::primary_pointer(scenario, target, false)
}

fn label_bounds(
    tree: &egui::accesskit::TreeUpdate,
    label: &str,
) -> TestResult<egui::accesskit::Rect> {
    let mut matches = tree.nodes.iter().filter_map(|(_, node)| {
        (node.role() == Role::Label && node.label() == Some(label))
            .then(|| node.bounds())
            .flatten()
    });
    let bounds = matches.next().ok_or("missing AX label bounds")?;
    if matches.next().is_some() {
        return Err("AX label bounds must be unique".into());
    }
    Ok(bounds)
}

fn document_paths(scenario: &Scenario) -> Vec<std::path::PathBuf> {
    scenario
        .owner
        .borrow()
        .view()
        .documents
        .into_iter()
        .map(|document| document.path)
        .collect()
}
