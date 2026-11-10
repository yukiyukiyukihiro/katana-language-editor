#![cfg(test)]

use super::create_menu::close_scope::menu_button_center_with_anchor_role;
use super::{Scenario, TestResult, click, drive, unique_center};
use crate::WorkspaceTabOutcome;
use katana_language_editor::HostProjectionProvider;

fn select_destination(scenario: &mut Scenario) -> TestResult {
    let submenu = open_add_submenu(scenario)?;
    let destination = menu_button_center_with_anchor_role(
        &submenu,
        "Group",
        "b.md",
        egui::accesskit::Role::Button,
    )?;
    click(
        &scenario.context,
        &mut scenario.root,
        destination,
        egui::PointerButton::Primary,
    )?;
    Ok(())
}

fn open_add_submenu(scenario: &mut Scenario) -> TestResult<egui::FullOutput> {
    let output = drive(&scenario.context, &mut scenario.root, Vec::new())?;
    let tab = unique_center(&output, "b.md", egui::accesskit::Role::Button)?;
    let menu = click(
        &scenario.context,
        &mut scenario.root,
        tab,
        egui::PointerButton::Secondary,
    )?;
    let add = unique_center(&menu, "Add to Group", egui::accesskit::Role::Button)?;
    click(
        &scenario.context,
        &mut scenario.root,
        add,
        egui::PointerButton::Primary,
    )
}

fn assert_applied(scenario: &mut Scenario, expected: &std::path::Path) -> TestResult {
    assert!(scenario.provider.advance_workspace_update()?);
    assert!(
        scenario.owner.borrow().view().groups.groups()[0]
            .members
            .iter()
            .any(|member| member == &expected.to_string_lossy())
    );
    assert!(
        matches!(scenario.log.drain().as_slice(), [WorkspaceTabOutcome::MembershipQueued { group, path },
        WorkspaceTabOutcome::Membership(operation)] if group == "g" && path.as_path() == expected
            && operation.outcome.save_before_open.as_ref().is_ok_and(|save| !save.has_failed()))
    );
    let lease = scenario
        .provider
        .synchronize_lease()
        .map_err(|error| format!("refresh: {error:?}"))?;
    scenario
        .root
        .synchronize_with_lease(lease)
        .map_err(|error| error.to_string())?;
    let output = drive(&scenario.context, &mut scenario.root, Vec::new())?;
    unique_center(&output, "b.md", egui::accesskit::Role::Button)?;
    assert!(!scenario.provider.advance_workspace_update()?);
    assert!(scenario.log.drain().is_empty());
    Ok(())
}

#[test]
fn public_group_submenu_defers_addition_and_preserves_documents() -> TestResult {
    let mut scenario = Scenario::new()?;
    let path = scenario
        .path
        .parent()
        .ok_or("fixture root missing")?
        .join("b.md");
    let bytes = std::fs::read(&path)?;
    let before = scenario.owner.borrow().view().groups.groups().to_vec();
    select_destination(&mut scenario)?;
    assert_eq!(scenario.owner.borrow().view().groups.groups(), before);
    assert_eq!(
        scenario.owner.borrow().pending_tab_group_add(),
        Some(("g", path.as_path()))
    );
    assert_eq!(std::fs::read(&path)?, bytes);
    assert_applied(&mut scenario, &path)?;
    assert_eq!(std::fs::read(&path)?, bytes);
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    Ok(())
}
