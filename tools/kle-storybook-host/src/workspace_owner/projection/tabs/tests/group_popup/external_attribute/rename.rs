#![cfg(test)]

use super::super::{Scenario, TestResult, click, drive};
use crate::{GroupLifecycleAction as Action, WorkspaceTabOutcome, WorkspaceTabRejection};
use egui::accesskit::Role;

#[path = "rename/readiness.rs"]
mod readiness;

const OLD_DRAFT: &str = "old draft";
const EXTERNAL_NAME: &str = "external name";
const CONTINUED_NAME: &str = "external name continued";

pub(super) fn run_external_rename_replaces_draft() -> TestResult {
    let mut scenario = Scenario::new()?;
    prepare_focused_draft(&mut scenario)?;
    assert_old_draft_was_queued(&mut scenario)?;
    apply_external_rename(&mut scenario)?;
    reject_stale_pending_action(&mut scenario)?;
    assert_external_name_is_delivered(&mut scenario)?;
    assert_following_input_uses_external_name(&mut scenario)?;
    Ok(())
}

#[test]
fn deleted_and_recreated_group_does_not_retain_old_draft() -> TestResult {
    let mut scenario = Scenario::new()?;
    prepare_focused_draft(&mut scenario)?;
    assert_old_draft_was_queued(&mut scenario)?;
    let original = scenario.owner.borrow().view().groups.groups().to_vec();
    let operation = scenario
        .owner
        .borrow_mut()
        .apply_group_lifecycle(Action::Ungroup { id: "g".into() })?;
    operation.binding_epoch?;
    assert!(!operation.outcome?.has_failed());
    scenario.owner.borrow_mut().context.groups = crate::TextTabGroups::new(original);
    apply_external_rename(&mut scenario)?;
    reject_stale_pending_action(&mut scenario)?;
    let output = scenario.refresh()?;
    assert!(readiness::text_input_value(&output, "Group name").is_err());
    assert_eq!(
        scenario.owner.borrow().view().groups.groups()[0].name,
        EXTERNAL_NAME
    );
    assert!(scenario.log.drain().is_empty());
    Ok(())
}

fn prepare_focused_draft(scenario: &mut Scenario) -> TestResult {
    let popup = scenario.open_header("Group")?;
    let position = readiness::ready_center(scenario, popup, "Group name", Role::TextInput)?;
    click(
        &scenario.context,
        &mut scenario.root,
        position,
        egui::PointerButton::Primary,
    )?;
    readiness::select_all(scenario)?;
    drive(
        &scenario.context,
        &mut scenario.root,
        vec![egui::Event::Text(OLD_DRAFT.into())],
    )?;
    Ok(())
}

fn assert_old_draft_was_queued(scenario: &mut Scenario) -> TestResult {
    let expected = Action::Rename {
        id: "g".into(),
        name: OLD_DRAFT.into(),
    };
    for attempt in 0..=6 {
        if scenario.owner.borrow().pending_group_popup_action() == Some(&expected) {
            assert!(matches!(scenario.log.drain().as_slice(),
                [WorkspaceTabOutcome::GroupQueued(actual)] if actual == &expected));
            return Ok(());
        }
        if attempt < 6 {
            drive(&scenario.context, &mut scenario.root, Vec::new())?;
        }
    }
    Err("old draft rename was not queued".into())
}

fn apply_external_rename(scenario: &mut Scenario) -> TestResult {
    let operation = scenario
        .owner
        .borrow_mut()
        .apply_group_lifecycle(Action::Rename {
            id: "g".into(),
            name: EXTERNAL_NAME.into(),
        })?;
    operation.binding_epoch?;
    assert!(!operation.outcome?.has_failed());
    Ok(())
}

fn reject_stale_pending_action(scenario: &mut Scenario) -> TestResult {
    assert!(scenario.provider.advance_workspace_update()?);
    assert!(matches!(
        scenario.log.drain().as_slice(),
        [WorkspaceTabOutcome::Rejected(
            WorkspaceTabRejection::QueuedGroupProjectionChanged
        )]
    ));
    assert!(
        scenario
            .owner
            .borrow()
            .pending_group_popup_action()
            .is_none()
    );
    Ok(())
}

fn assert_external_name_is_delivered(scenario: &mut Scenario) -> TestResult {
    let output = scenario.refresh()?;
    assert_eq!(
        readiness::text_input_value(&output, "Group name")?,
        EXTERNAL_NAME
    );
    assert!(scenario.log.drain().is_empty());
    Ok(())
}

fn assert_following_input_uses_external_name(scenario: &mut Scenario) -> TestResult {
    drive(
        &scenario.context,
        &mut scenario.root,
        vec![egui::Event::Text(" continued".into())],
    )?;
    assert!(
        scenario
            .owner
            .borrow()
            .pending_group_popup_action()
            .is_none()
    );
    assert!(scenario.log.drain().is_empty());
    let continued = drive(&scenario.context, &mut scenario.root, Vec::new())?;
    assert_eq!(
        readiness::text_input_value(&continued, "Group name")?,
        CONTINUED_NAME
    );
    assert_new_rename_is_queued(scenario)
}

fn assert_new_rename_is_queued(scenario: &Scenario) -> TestResult {
    assert_eq!(
        scenario.owner.borrow().pending_group_popup_action(),
        Some(&Action::Rename {
            id: "g".into(),
            name: CONTINUED_NAME.into(),
        })
    );
    assert!(matches!(scenario.log.drain().as_slice(),
        [WorkspaceTabOutcome::GroupQueued(Action::Rename { name, .. })]
            if name == CONTINUED_NAME));
    Ok(())
}
