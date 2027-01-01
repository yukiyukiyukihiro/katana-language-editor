use super::WorkspaceOwnerFault;
use crate::workspace_owner::tests::fixture::Fixture;
use crate::{GroupLifecycleAction, GroupPopupApplyError};

#[test]
fn queued_group_keeps_epoch_overflow_before_stale_rejection()
-> Result<(), Box<dyn std::error::Error>> {
    let mut fixture = Fixture::new(Some(0), false)?;
    let action = GroupLifecycleAction::Ungroup { id: "g".into() };
    fixture.owner.queue_group_popup_action(action.clone())?;
    fixture
        .owner
        .authorize_pending_group_action(&action, uuid::Uuid::new_v4());
    fixture.owner.coordinator.owner_binding.fault = Some(WorkspaceOwnerFault::EpochOverflow);
    let groups = fixture.owner.view().groups.groups().to_vec();
    let before = std::fs::read(&fixture.paths[0])?;
    assert!(matches!(
        fixture.owner.apply_pending_group_popup_action(),
        Err(GroupPopupApplyError::Owner(
            WorkspaceOwnerFault::EpochOverflow
        ))
    ));
    assert!(fixture.owner.pending_group_popup_action().is_none());
    assert_eq!(fixture.owner.view().groups.groups(), groups);
    assert_eq!(std::fs::read(&fixture.paths[0])?, before);
    assert!(fixture.owner.apply_pending_group_popup_action()?.is_none());
    Ok(())
}
