use super::*;
use common::raw_path;

#[test]
fn removing_a_member_cleans_every_group_that_becomes_empty() -> TestResult {
    assert_all_memberships_removed()
}

fn assert_all_memberships_removed() -> TestResult {
    let mut case = case_with_a_in_two_groups()?;
    let mut before = case.snapshot()?;
    before.pending_tab_group_removal = Some(case.files[0].clone());
    case.accepted(
        1,
        TabStripProposalOperation::RemoveFromGroup(case.tabs[0].clone()),
    )?;
    assertions::assert_unchanged(&case, &before)?;
    case.advance_workspace_update()?;
    assert_groups_removed_and_documents_kept(&case, &before.documents)?;
    assert_group_save_outcome(&case)
}

fn case_with_a_in_two_groups() -> TestResult<Case> {
    fixture::case_with_setup(Some(0), false, |owner| {
        let path = raw_path(owner, 0)?.to_string_lossy().into_owned();
        owner.context.groups =
            crate::TextTabGroups::new(vec![group("first", path.clone()), group("second", path)]);
        Ok(())
    })
}

fn group(id: &str, path: String) -> crate::TextTabGroup {
    crate::TextTabGroup {
        id: id.into(),
        name: id.into(),
        color_hex: "#4A90D9".into(),
        collapsed: false,
        members: vec![path],
    }
}

fn assert_groups_removed_and_documents_kept(
    case: &Case,
    documents: &[crate::WorkspaceDocumentView],
) -> TestResult {
    let after = case.snapshot()?;
    assert!(after.groups.is_empty());
    assert_eq!(after.documents, documents);
    Ok(())
}

fn assert_group_save_outcome(case: &Case) -> TestResult {
    assert!(matches!(
        case.log.drain().as_slice(),
        [
            WorkspaceTabOutcome::MembershipRemovalQueued(path),
            WorkspaceTabOutcome::Group(crate::WorkspaceOperation { outcome: Ok(_), .. })
        ] if path == &case.files[0]
    ));
    Ok(())
}
