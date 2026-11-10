use super::{
    Case, TestResult, WorkspaceTabOutcome, WorkspaceTabRejection, assert_added, assert_once,
    assertions, queue_add,
};
use crate::{GroupLifecycleAction, SelectionIntent};

#[test]
fn group_generation_rejects_add_after_destination_returns_to_same_value() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    queue_add(&mut case)?;
    restore_group_value(&case)?;
    let mut before = case.snapshot()?;
    before.pending_tab_group_add = None;
    case.advance_workspace_update()?;
    assert!(matches!(
        case.log.drain().as_slice(),
        [
            WorkspaceTabOutcome::MembershipQueued { .. },
            WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::QueuedGroupProjectionChanged)
        ]
    ));
    assertions::assert_unchanged(&case, &before)?;
    assert_once(&case)
}

fn restore_group_value(case: &Case) -> TestResult {
    let original = case.snapshot()?.groups;
    for name in ["Changed", original[0].name.as_str()] {
        let renamed =
            case.owner
                .borrow_mut()
                .apply_group_lifecycle(GroupLifecycleAction::Rename {
                    id: original[0].id.clone(),
                    name: name.into(),
                })?;
        renamed.binding_epoch?;
        assert!(!renamed.outcome?.has_failed());
    }
    assert_eq!(case.snapshot()?.groups, original);
    Ok(())
}

#[test]
fn group_generation_rejects_removal_after_group_returns_to_same_value() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.accepted(
        1,
        super::TabStripProposalOperation::RemoveFromGroup(case.tabs[0].clone()),
    )?;
    restore_group_value(&case)?;
    let mut before = case.snapshot()?;
    before.pending_tab_group_removal = None;
    case.advance_workspace_update()?;
    assert!(matches!(
        case.log.drain().as_slice(),
        [
            WorkspaceTabOutcome::MembershipRemovalQueued(_),
            WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::QueuedGroupProjectionChanged)
        ]
    ));
    assertions::assert_unchanged(&case, &before)?;
    assert_once(&case)
}

#[test]
fn group_generation_keeps_add_after_unrelated_active_tab_change() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    queue_add(&mut case)?;
    case.owner
        .borrow_mut()
        .select_document(&case.files[2], SelectionIntent::Foreground)?
        .binding_epoch?;
    case.advance_workspace_update()?;
    assert_added(&case)?;
    assert_once(&case)
}
