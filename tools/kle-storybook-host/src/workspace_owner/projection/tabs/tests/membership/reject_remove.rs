use super::*;
use common::{expect_rejected, raw_path, raw_target};

#[test]
fn nonmember_removal_is_rejected_without_model_or_filesystem_changes() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let tab = raw_target(&case, 2)?;
    expect_rejected(
        &mut case,
        1,
        TabStripProposalOperation::RemoveFromGroup(tab),
        WorkspaceTabRejection::OperationNotOffered,
    )
}

#[test]
fn pinned_member_removal_is_rejected_without_model_or_filesystem_changes() -> TestResult {
    let mut case = pinned_member_case()?;
    assert_eq!(
        case.owner
            .borrow()
            .coordinator
            .registry_for_owner()
            .owner_tab_record(0)
            .map(|(_, path, pinned)| (path.to_owned(), pinned)),
        Some((case.files[2].clone(), true))
    );
    let tab = raw_target(&case, 0)?;
    expect_rejected(
        &mut case,
        1,
        TabStripProposalOperation::RemoveFromGroup(tab),
        WorkspaceTabRejection::OperationNotOffered,
    )
}

fn pinned_member_case() -> TestResult<Case> {
    fixture::case_with_setup(Some(0), false, |owner| {
        let path = raw_path(owner, 2)?.to_string_lossy().into_owned();
        owner.toggle_pin(2)?;
        let mut groups = owner.context.groups.groups().to_vec();
        groups[0].members.push(path);
        owner.context.groups = crate::TextTabGroups::new(groups);
        Ok(())
    })
}
