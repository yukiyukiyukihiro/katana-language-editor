#![cfg(test)]

use super::{Scenario, TestResult};
use crate::{
    GroupLifecycleAction as Action, TextTabGroups, WorkspaceTabOutcome, WorkspaceTabRejection,
};

#[path = "queued_authorization/current_session.rs"]
mod current_session;
#[path = "queued_authorization/diagnostics.rs"]
mod diagnostics;
#[path = "queued_authorization/input.rs"]
mod input;
#[path = "queued_authorization/retention_conflict.rs"]
mod retention_conflict;
#[path = "queued_authorization/snapshot.rs"]
mod snapshot;

#[test]
fn real_root_revokes_each_queued_action_after_identical_group_restoration() -> TestResult {
    for action in [
        Action::Rename {
            id: "g".into(),
            name: "Renamed".into(),
        },
        Action::Recolor {
            id: "g".into(),
            color_hex: "#D94A4A".into(),
        },
        Action::Ungroup { id: "g".into() },
        Action::Close { id: "g".into() },
    ] {
        check_revoked(action)?;
    }
    Ok(())
}

fn check_revoked(action: Action) -> TestResult {
    let mut scenario = Scenario::new()?;
    let original = scenario.owner.borrow().view().groups.groups().to_vec();
    input::enqueue(&mut scenario, &action)?;
    assert_eq!(
        scenario.owner.borrow().pending_group_popup_action(),
        Some(&action)
    );
    assert!(matches!(scenario.log.drain().as_slice(),
        [WorkspaceTabOutcome::GroupQueued(actual)] if actual == &action));
    restore_identical_group(&scenario, &original)?;
    assert_revoked(&scenario)
}

fn assert_revoked(scenario: &Scenario) -> TestResult {
    let baseline = snapshot::capture(scenario)?;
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
    assert_eq!(snapshot::capture(scenario)?, baseline);
    assert!(!scenario.provider.advance_workspace_update()?);
    assert!(scenario.log.drain().is_empty());
    assert_eq!(snapshot::capture(scenario)?, baseline);
    Ok(())
}

fn restore_identical_group(scenario: &Scenario, original: &[crate::TextTabGroup]) -> TestResult {
    let mut owner = scenario.owner.borrow_mut();
    let result = owner.apply_group_lifecycle(Action::Ungroup { id: "g".into() })?;
    result.binding_epoch?;
    assert!(!result.outcome?.has_failed());
    owner.context.groups = TextTabGroups::new(original.to_vec());
    assert_eq!(owner.view().groups.groups(), original);
    Ok(())
}
