#![cfg(test)]

use super::{Action, Scenario, TestResult, WorkspaceTabOutcome, WorkspaceTabRejection, input};
use crate::workspace_owner::projection::tabs::tests::root_membership::{click, drive};
use egui::accesskit::Role;

#[path = "retention_conflict/support.rs"]
mod support;

#[test]
fn own_recolor_keeps_popup_on_same_root_after_normal_synchronization() -> TestResult {
    let mut scenario = Scenario::new()?;
    let documents = scenario.owner.borrow().view().documents.clone();
    input::enqueue(&mut scenario, &support::recolor())?;
    support::assert_queued(&scenario, &support::recolor());
    support::advance_applied(&scenario)?;
    let output = scenario.refresh()?;
    let output = support::ready_popup(&mut scenario, output)?;
    let point = input::center(&output, "Ungroup", Role::Button)?.ok_or("missing Ungroup")?;
    click(
        &scenario.context,
        &mut scenario.root,
        point,
        egui::PointerButton::Primary,
    )?;
    support::assert_queued(&scenario, &Action::Ungroup { id: "g".into() });
    support::advance_applied(&scenario)?;
    assert!(scenario.owner.borrow().view().groups.groups().is_empty());
    assert_eq!(scenario.owner.borrow().view().documents, documents);
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    assert!(!scenario.provider.advance_workspace_update()?);
    Ok(())
}

#[test]
fn text_and_palette_release_in_one_frame_only_apply_recolor() -> TestResult {
    let mut scenario = Scenario::new()?;
    support::text_and_palette_release(&mut scenario)?;
    assert_no_unconfirmed_proposal(&scenario);
    drive(&scenario.context, &mut scenario.root, Vec::new())?;
    support::assert_queued(&scenario, &support::recolor());
    support::advance_applied(&scenario)?;
    for _ in 0..6 {
        scenario.refresh()?;
        let notices = scenario.log.drain();
        assert!(
            notices.is_empty(),
            "unexpected notification after Recolor: {notices:?}"
        );
        assert!(!scenario.provider.advance_workspace_update()?);
        assert!(scenario.log.drain().is_empty());
    }
    let owner = scenario.owner.borrow();
    let groups = owner.view().groups.groups().to_vec();
    assert_eq!(groups[0].name, "Group");
    assert_eq!(groups[0].color_hex, "#D94A4A");
    assert!(owner.pending_group_popup_action().is_none());
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    Ok(())
}

#[test]
fn external_recolor_rejects_old_rename_without_retaining_its_draft() -> TestResult {
    let mut scenario = Scenario::new()?;
    let rename = Action::Rename {
        id: "g".into(),
        name: "Renamed".into(),
    };
    input::enqueue(&mut scenario, &rename)?;
    support::assert_queued(&scenario, &rename);
    apply_external_recolor(&scenario)?;
    assert!(scenario.provider.advance_workspace_update()?);
    assert!(matches!(
        scenario.log.drain().as_slice(),
        [WorkspaceTabOutcome::Rejected(
            WorkspaceTabRejection::QueuedGroupProjectionChanged
        )]
    ));
    for _ in 0..6 {
        assert_original_popup(&mut scenario)?;
    }
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    Ok(())
}

fn apply_external_recolor(scenario: &Scenario) -> TestResult {
    let operation = scenario
        .owner
        .borrow_mut()
        .apply_group_lifecycle(support::recolor())?;
    operation.binding_epoch?;
    assert!(!operation.outcome?.has_failed());
    Ok(())
}

fn assert_original_popup(scenario: &mut Scenario) -> TestResult {
    let output = scenario.refresh()?;
    let tree = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing AX tree")?;
    let values: Vec<_> = tree
        .nodes
        .iter()
        .filter_map(|(_, node)| editor_value(node))
        .collect();
    assert_eq!(values, ["Group"]);
    for label in super::super::CONTROLS {
        assert!(input::center(&output, label, Role::Button)?.is_some());
    }
    assert!(!scenario.provider.advance_workspace_update()?);
    assert!(scenario.log.drain().is_empty());
    let owner = scenario.owner.borrow();
    assert!(owner.pending_group_popup_action().is_none());
    assert_eq!(owner.view().groups.groups()[0].name, "Group");
    assert_eq!(owner.view().groups.groups()[0].color_hex, "#D94A4A");
    Ok(())
}

fn editor_value(node: &egui::accesskit::Node) -> Option<&str> {
    if node.role() == Role::TextInput && node.label() == Some("Group name") {
        node.value()
    } else {
        None
    }
}

fn assert_no_unconfirmed_proposal(scenario: &Scenario) {
    /* WHY: 確定前にどちらの候補も配送しない。次のフレームで一度だけ仲裁する。 */
    assert!(scenario.log.drain().is_empty());
    assert!(
        scenario
            .owner
            .borrow()
            .pending_group_popup_action()
            .is_none()
    );
}
