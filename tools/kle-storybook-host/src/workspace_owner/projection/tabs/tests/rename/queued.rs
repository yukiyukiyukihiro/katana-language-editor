#![cfg(test)]

use super::{TestResult, assertions};
use crate::WorkspaceTabOutcome;

#[test]
fn same_current_name_notification_keeps_the_prior_queued_change() -> TestResult {
    let mut case = super::offered_case("Group", true)?;
    super::rename(&mut case, 1, "pending").map_err(|error| format!("rename: {error:?}"))?;
    let before = case.snapshot()?;
    super::rename(&mut case, 2, "Group").map_err(|error| format!("rename: {error:?}"))?;
    assertions::assert_unchanged(&case, &before)?;
    case.advance_workspace_update()?;
    assert_eq!(
        case.owner.borrow().view().groups.groups()[0].name,
        "pending"
    );
    assert_eq!(
        super::super::group_operations::persisted_session(&case)?["groups"][0]["name"],
        "pending"
    );
    assert!(matches!(case.log.drain().as_slice(), [
        WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::Rename { id, name }),
        WorkspaceTabOutcome::Unchanged,
        WorkspaceTabOutcome::Group(crate::WorkspaceOperation { outcome: Ok(report), .. })
    ] if id == "g" && name == "pending" && !report.has_failed()));
    Ok(())
}
