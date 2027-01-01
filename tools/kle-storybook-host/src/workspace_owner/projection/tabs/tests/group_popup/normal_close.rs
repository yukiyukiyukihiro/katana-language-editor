#![cfg(test)]

use super::{Operation, Scenario, TestResult, actions, click, has_button, unique_center};
use crate::workspace_owner::tests::fixture::Fixture;
use crate::{ActiveDocumentView, WorkspaceTabOutcome};
use egui::accesskit::Role;
use serde_json::Value;

#[test]
fn normal_group_close_selects_last_remaining_document_and_persists() -> TestResult {
    let mut scenario = close_dirty_group()?;
    assert_saved_close(&scenario)?;
    let frame = scenario.refresh()?;
    unique_center(&frame, "b.md", Role::Label)?;
    Ok(())
}

fn close_dirty_group() -> TestResult<Scenario> {
    let mut scenario = Scenario::from_fixture(Fixture::new(Some(0), true)?)?;
    let menu = scenario.open_header("Group")?;
    let point = unique_center(&menu, "Close Group", Role::Button)?;
    click(
        &scenario.context,
        &mut scenario.root,
        point,
        egui::PointerButton::Primary,
    )?;
    assert_eq!(scenario.owner.borrow().view().documents.len(), 3);
    assert!(scenario.provider.advance_workspace_update()?);
    actions::assert_applied(&mut scenario, Operation::Close)?;
    Ok(scenario)
}

#[test]
fn normal_group_close_then_restore_reads_disk_and_does_not_recreate_group() -> TestResult {
    let mut scenario = close_dirty_group()?;
    assert_saved_close(&scenario)?;
    let before = read_saved(&scenario)?;
    let menu = open_tab_menu(&mut scenario, Role::Label)?;
    let point = unique_center(&menu, "Restore Closed Tab", Role::Button)?;
    click(
        &scenario.context,
        &mut scenario.root,
        point,
        egui::PointerButton::Primary,
    )?;
    assert!(scenario.owner.borrow().pending_tab_restore());
    assert_eq!(read_saved(&scenario)?, before);
    assert!(scenario.provider.advance_workspace_update()?);
    assert_restored(&scenario, before)?;
    let frame = scenario.refresh()?;
    unique_center(&frame, "a.md", Role::Label)?;
    assert!(!scenario.provider.advance_workspace_update()?);
    let menu = open_tab_menu(&mut scenario, Role::Button)?;
    assert!(!has_button(&menu, "Restore Closed Tab")?);
    Ok(())
}

#[path = "normal_close/last_group.rs"]
mod last_group;

fn open_tab_menu(scenario: &mut Scenario, role: Role) -> TestResult<egui::FullOutput> {
    let frame = scenario.refresh()?;
    let point = unique_center(&frame, "b.md", role)?;
    click(
        &scenario.context,
        &mut scenario.root,
        point,
        egui::PointerButton::Secondary,
    )
}

fn assert_restored(scenario: &Scenario, expected: Value) -> TestResult {
    let owner = scenario.owner.borrow();
    let view = owner.view();
    let ActiveDocumentView::Text { path, state } = view.active else {
        return Err("restored document is not active text".into());
    };
    assert_eq!(path, scenario.path);
    assert_eq!(state.text.as_bytes(), scenario.bytes);
    assert!(!state.dirty);
    assert!(view.groups.groups().is_empty());
    assert!(!owner.pending_tab_restore());
    assert!(
        owner
            .coordinator
            .registry_for_owner()
            .recently_closed()
            .next()
            .is_none()
    );
    assert!(matches!(scenario.log.drain().as_slice(),
        [WorkspaceTabOutcome::RestoreQueued, WorkspaceTabOutcome::Restore(operation)]
        if operation.binding_epoch.is_ok() && operation.outcome.as_ref().is_some_and(|report|
            report.path == scenario.path && report.final_save.as_ref().is_ok_and(|save| !save.has_failed()))));
    assert_restore_session(scenario, expected)
}

fn assert_restore_session(scenario: &Scenario, mut expected: Value) -> TestResult {
    let path = serde_json::to_value(&scenario.path)?;
    expected["active_path"] = path.clone();
    assert_eq!(expected["expanded_directories"], Value::Array(Vec::new()));
    expected["expanded_directories"] = expanded_ancestors(&scenario.path)?;
    expected["tabs"]
        .as_array_mut()
        .ok_or("saved tabs missing")?
        .push(Value::Object(serde_json::Map::from_iter([
            ("path".into(), path),
            ("pinned".into(), Value::Bool(false)),
        ])));
    assert_eq!(read_saved(scenario)?, expected);
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    Ok(())
}

fn expanded_ancestors(path: &std::path::Path) -> TestResult<Value> {
    let mut paths: Vec<_> = path
        .ancestors()
        .skip(1)
        .filter(|ancestor| !ancestor.as_os_str().is_empty())
        .map(|ancestor| ancestor.to_string_lossy().into_owned())
        .collect();
    paths.sort_unstable();
    Ok(serde_json::to_value(paths)?)
}

fn read_saved(scenario: &Scenario) -> TestResult<Value> {
    let root = scenario.path.parent().ok_or("fixture root missing")?;
    let path = scenario
        .owner
        .borrow()
        .context
        .store
        .workspace_state_path(root)?;
    let mut value: Value = serde_json::from_slice(&std::fs::read(path)?)?;
    value["expanded_directories"]
        .as_array_mut()
        .ok_or("saved expanded directories missing")?
        .sort_by(|left, right| left.as_str().cmp(&right.as_str()));
    Ok(value)
}

fn assert_saved_close(scenario: &Scenario) -> TestResult {
    let owner = scenario.owner.borrow();
    assert_eq!(owner.view().raw_active_index, Some(1));
    assert_eq!(owner.view().pending_close_confirm, None);
    let closed = owner
        .coordinator
        .registry_for_owner()
        .recently_closed()
        .collect::<Vec<_>>();
    assert_eq!(closed, [(scenario.path.as_path(), false)]);
    let root = scenario.path.parent().ok_or("fixture root missing")?;
    let saved: Value = serde_json::from_slice(&std::fs::read(
        owner.context.store.workspace_state_path(root)?,
    )?)?;
    assert_eq!(
        saved["active_path"],
        serde_json::to_value(root.join("b.md"))?
    );
    assert_eq!(
        saved["tabs"][0]["path"],
        serde_json::to_value(root.join("missing.md"))?
    );
    assert_eq!(
        saved["tabs"][1]["path"],
        serde_json::to_value(root.join("b.md"))?
    );
    Ok(())
}
