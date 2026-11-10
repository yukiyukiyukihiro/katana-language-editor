use super::*;
use crate::GroupLifecycleAction as Action;
use crate::workspace_owner::pending_tab_action::{PendingTabAction, TabActionPhase};

#[test]
fn component_ignored_popup_restores_action_authorization_and_phase() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let close = TabStripProposalOperation::CloseGroup(case.groups[0].clone());
    send(&mut case, 1, close, Origin::GroupPopup)?;
    let old = authorize_and_snapshot(&case)?;
    let recolor = TabStripProposalOperation::RecolorGroup {
        group: case.groups[0].clone(),
        swatch: case.colors[0].clone(),
    };
    send(&mut case, 2, recolor, Origin::GroupPopup)?;
    let owner = case.owner.borrow();
    assert!(
        matches!(&owner.pending_tab_action.action, PendingTabAction::Group(selection) if selection == &old)
    );
    assert!(matches!(
        owner.pending_tab_action.phase,
        Some(TabActionPhase::Navigation)
    ));
    assert!(matches!(
        case.log.drain().as_slice(),
        [
            WorkspaceTabOutcome::GroupQueued(_),
            WorkspaceTabOutcome::Unchanged
        ]
    ));
    Ok(())
}

fn authorize_and_snapshot(case: &Case) -> TestResult<crate::GroupPopupActionSelection> {
    let mut owner = case.owner.borrow_mut();
    let action = Action::Close { id: "g".into() };
    owner.authorize_pending_group_action(&action, uuid::Uuid::from_u128(42));
    owner.pending_tab_action.phase = Some(TabActionPhase::Navigation);
    assert!(
        owner
            .queue_group_popup_action(Action::ToggleCollapse { id: "g".into() })
            .is_err()
    );
    assert!(matches!(
        owner.pending_tab_action.phase,
        Some(TabActionPhase::Navigation)
    ));
    match &owner.pending_tab_action.action {
        PendingTabAction::Group(selection) => Ok(selection.clone()),
        _ => Err("group candidate missing".into()),
    }
}

#[test]
fn component_group_consumer_consumes_slot_even_on_rejection() -> TestResult {
    let case = Case::new(Some(0), false)?;
    let mut owner = case.owner.borrow_mut();
    owner.queue_group_popup_action(Action::Close { id: "g".into() })?;
    owner.authorize_pending_group_action(
        &Action::Close { id: "g".into() },
        uuid::Uuid::from_u128(42),
    );
    owner.pending_tab_action.phase = Some(TabActionPhase::Navigation);
    assert!(matches!(
        owner.apply_pending_group_popup_action(),
        Err(crate::GroupPopupApplyError::ProjectionChanged)
    ));
    assert!(owner.pending_group_popup_action().is_none());
    assert!(owner.pending_tab_action.phase.is_none());
    assert!(owner.apply_pending_group_popup_action()?.is_none());
    Ok(())
}

#[test]
fn component_direct_ignored_popup_keeps_action_authorization_and_phase() -> TestResult {
    let case = Case::new(Some(0), false)?;
    let close = Action::Close { id: "g".into() };
    case.owner.borrow_mut().queue_group_popup_action(close)?;
    let old = authorize_and_snapshot(&case)?;
    let mut owner = case.owner.borrow_mut();
    owner.queue_group_popup_action(Action::Rename {
        id: "g".into(),
        name: "ignored".into(),
    })?;
    assert!(matches!(&owner.pending_tab_action.action,
        PendingTabAction::Group(selection) if selection == &old));
    assert!(matches!(
        owner.pending_tab_action.phase,
        Some(TabActionPhase::Navigation)
    ));
    Ok(())
}
