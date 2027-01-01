#![cfg(test)]

use super::{Scenario, TestResult, click, drive, unique_center};
use crate::{GroupLifecycleAction, WorkspaceTabOutcome};
use egui::accesskit::{Role, TreeUpdate};
use katana_language_editor::HostProjectionProvider;
use serde_json::Value;
use std::path::{Path, PathBuf};

#[path = "root_collapse/edge_cases.rs"]
mod edge_cases;

fn click_header(
    scenario: &mut Scenario,
    was_collapsed: bool,
    expected_members: &[(&str, Option<Role>)],
) -> TestResult {
    let before = drive(&scenario.context, &mut scenario.root, Vec::new())?;
    assert_member_roles(&before, expected_members)?;
    let header = unique_center(&before, "Group", Role::Button)?;
    click(
        &scenario.context,
        &mut scenario.root,
        header,
        egui::PointerButton::Primary,
    )?;
    assert_eq!(
        scenario.owner.borrow().view().groups.groups()[0].collapsed,
        was_collapsed
    );
    assert_eq!(
        scenario.owner.borrow().pending_group_popup_action(),
        Some(&GroupLifecycleAction::ToggleCollapse { id: "g".into() })
    );
    Ok(())
}

fn apply_toggle(
    scenario: &mut Scenario,
    collapsed: bool,
    expected_active: Option<usize>,
    expected_members: &[(&str, Option<Role>)],
) -> TestResult {
    assert!(scenario.provider.advance_workspace_update()?);
    let owner = scenario.owner.borrow();
    assert_eq!(owner.view().groups.groups()[0].collapsed, collapsed);
    assert_eq!(owner.view().raw_active_index, expected_active);
    drop(owner);
    let lease = scenario
        .provider
        .synchronize_lease()
        .map_err(|error| format!("refresh: {error:?}"))?;
    scenario
        .root
        .synchronize_with_lease(lease)
        .map_err(|error| error.to_string())?;
    let frame = drive(&scenario.context, &mut scenario.root, Vec::new())?;
    assert_member_roles(&frame, expected_members)?;
    assert!(!scenario.provider.advance_workspace_update()?);
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    assert!(matches!(scenario.log.drain().as_slice(), [
        WorkspaceTabOutcome::GroupQueued(GroupLifecycleAction::ToggleCollapse { id }),
        WorkspaceTabOutcome::Group(operation)
    ] if id == "g" && operation.outcome.as_ref().is_ok_and(|report| !report.has_failed())));
    Ok(())
}

fn assert_member_roles(frame: &egui::FullOutput, expected: &[(&str, Option<Role>)]) -> TestResult {
    let tree: &TreeUpdate = frame
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing AX tree")?;
    for (label, role) in expected {
        let roles = tree
            .nodes
            .iter()
            .filter_map(|(_, node)| member_role(node, label))
            .collect::<Vec<_>>();
        assert_eq!(
            roles,
            role.as_slice(),
            "unexpected accessibility role for {label}"
        );
    }
    Ok(())
}

fn member_role(node: &egui::accesskit::Node, label: &str) -> Option<Role> {
    (node.label() == Some(label)).then(|| node.role())
}

fn session_path(scenario: &Scenario) -> TestResult<PathBuf> {
    let directory = scenario.path.parent().ok_or("missing fixture directory")?;
    Ok(scenario
        .owner
        .borrow()
        .context
        .store
        .workspace_state_path(directory)?)
}

fn read_session(path: &Path) -> TestResult<Value> {
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}

#[test]
fn header_click_defers_toggle_then_persists_active_and_reprojects_member_visibility() -> TestResult
{
    let mut scenario = Scenario::new()?;
    let session = session_path(&scenario)?;
    assert!(!session.try_exists()?);
    click_header(&mut scenario, false, &[("a.md", Some(Role::Label))])?;
    assert!(!session.try_exists()?);
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    apply_toggle(&mut scenario, true, Some(1), &[("a.md", None)])?;
    let mut expected = read_session(&session)?;
    assert_eq!(expected["groups"][0]["collapsed"], Value::Bool(true));
    assert_eq!(
        expected["active_path"],
        serde_json::to_value(scenario.path.with_file_name("missing.md"))?
    );
    click_header(&mut scenario, true, &[("a.md", None)])?;
    assert_eq!(read_session(&session)?, expected);
    apply_toggle(
        &mut scenario,
        false,
        Some(1),
        &[("a.md", Some(Role::Button))],
    )?;
    expected["groups"][0]["collapsed"] = Value::Bool(false);
    assert_eq!(read_session(&session)?, expected);
    Ok(())
}
