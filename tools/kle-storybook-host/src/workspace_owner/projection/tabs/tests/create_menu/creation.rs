#![cfg(test)]

use super::{Scenario, TestResult};
use crate::{WorkspaceTabOutcome, WorkspaceTabRejection};

#[test]
fn flat_create_click_queues_once_then_creates_with_fixed_defaults() -> TestResult {
    let scenario = queue_flat_create()?;
    assert!(scenario.provider.advance_workspace_update()?);
    assert!(!scenario.provider.advance_workspace_update()?);
    assert_created(&scenario)
}

#[test]
fn flat_create_rejects_old_click_after_same_path_reopens() -> TestResult {
    let scenario = queue_flat_create()?;
    {
        let mut owner = scenario.owner.borrow_mut();
        owner.force_close_document(0)?.binding_epoch?;
        owner
            .select_document(&scenario.path, crate::SelectionIntent::Foreground)?
            .binding_epoch?;
    }
    assert_rejected_creation(&scenario, WorkspaceTabRejection::UnknownTarget)
}

#[test]
fn flat_create_rejects_tab_pinned_after_click() -> TestResult {
    let scenario = queue_flat_create()?;
    scenario.owner.borrow_mut().toggle_pin(0)?.binding_epoch?;
    assert_rejected_creation(&scenario, WorkspaceTabRejection::OperationNotOffered)
}

fn assert_rejected_creation(scenario: &Scenario, expected: WorkspaceTabRejection) -> TestResult {
    let settings = scenario._directory.path().join("settings.json");
    let before = std::fs::read(&settings)?;
    assert!(scenario.provider.advance_workspace_update()?);
    assert!(!scenario.provider.advance_workspace_update()?);
    let owner = scenario.owner.borrow();
    assert!(owner.view().groups.groups().is_empty());
    assert!(owner.pending_inline_rename_group().is_none());
    assert_eq!(std::fs::read(settings)?, before);
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    assert!(matches!(scenario.log.drain().as_slice(),
        [WorkspaceTabOutcome::CreationQueued(path), WorkspaceTabOutcome::Rejected(reason)]
        if path == &scenario.path && *reason == expected
    ));
    Ok(())
}

fn queue_flat_create() -> TestResult<Scenario> {
    let case = super::fixture::case_with_setup(Some(0), false, |owner| {
        owner.context.groups = crate::TextTabGroups::new(Vec::new());
        Ok(())
    })?;
    let mut scenario = Scenario::from_case(case)?;
    let menu = scenario.open_tab_menu()?;
    let create = super::unique_center(&menu, "Create New Group", egui::accesskit::Role::Button)?;
    super::click(
        &scenario.context,
        &mut scenario.root,
        create,
        egui::PointerButton::Primary,
    )?;
    assert!(scenario.owner.borrow().view().groups.groups().is_empty());
    assert_eq!(
        scenario.owner.borrow().pending_tab_group_creation(),
        Some(scenario.path.as_path())
    );
    Ok(scenario)
}

pub(super) fn assert_created(scenario: &Scenario) -> TestResult {
    let owner = scenario.owner.borrow();
    assert!(owner.pending_tab_group_creation().is_none());
    let id = owner
        .pending_inline_rename_group()
        .ok_or("rename start request missing")?;
    let groups = owner.view().groups.groups();
    let group = groups
        .iter()
        .find(|group| group.id == id)
        .ok_or("created group missing")?;
    assert_eq!(group.name, "");
    assert_eq!(group.color_hex, "#4A90D9");
    let member = scenario.path.to_string_lossy().into_owned();
    assert_eq!(group.members, [member]);
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    assert!(matches!(
        scenario.log.drain().as_slice(),
        [WorkspaceTabOutcome::CreationQueued(path), WorkspaceTabOutcome::Creation(_)] if path == &scenario.path
    ));
    Ok(())
}
