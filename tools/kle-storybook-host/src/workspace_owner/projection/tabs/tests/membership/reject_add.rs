use super::*;
use common::{expect_rejected, raw_path, raw_target};
use katana_ui_core::egui::text_command_surface::TabStripGroupTarget;

#[test]
fn existing_member_add_is_rejected_without_model_or_filesystem_changes() -> TestResult {
    let mut case = case_with_b_already_member()?;
    reject_add_b(&mut case)
}

fn case_with_b_already_member() -> TestResult<Case> {
    fixture::case_with_setup(Some(0), false, |owner| {
        let path = raw_path(owner, 2)?.to_string_lossy().into_owned();
        let mut groups = owner.context.groups.groups().to_vec();
        groups[0].members.push(path);
        owner.context.groups = crate::TextTabGroups::new(groups);
        Ok(())
    })
}

fn reject_add_b(case: &mut Case) -> TestResult {
    let tab = raw_target(case, 2)?;
    let group = case.groups[0].clone();
    expect_rejected(
        case,
        1,
        TabStripProposalOperation::MoveTabToGroup { tab, group },
        WorkspaceTabRejection::OperationNotOffered,
    )
}

#[test]
fn demo_group_id_is_rejected_but_demo_name_with_ordinary_id_is_allowed() -> TestResult {
    reject_demo_id()?;
    accept_ordinary_id_named_demo()
}

fn reject_demo_id() -> TestResult {
    let mut case = fixture::case_with_group(Some(0), false, "demo", "Ordinary")?;
    reject_add_b(&mut case)
}

fn accept_ordinary_id_named_demo() -> TestResult {
    let mut case = fixture::case_with_group(Some(0), false, "ordinary-id", "demo")?;
    add_b(&mut case)?;
    case.advance_workspace_update()?;
    assert!(
        case.owner.borrow().view().groups.groups()[0]
            .members
            .iter()
            .any(|path| path == &case.files[2].to_string_lossy())
    );
    assert_membership_event(&case)
}

fn add_b(case: &mut Case) -> TestResult {
    let tab = raw_target(case, 2)?;
    let group = case.groups[0].clone();
    case.accepted(1, TabStripProposalOperation::MoveTabToGroup { tab, group })
}

fn assert_membership_event(case: &Case) -> TestResult {
    assert!(matches!(
        case.log.drain().as_slice(),
        [
            WorkspaceTabOutcome::MembershipQueued { group, path },
            WorkspaceTabOutcome::Membership(crate::WorkspaceOperation { .. })
        ] if group == "ordinary-id" && path == &case.files[2]
    ));
    Ok(())
}

#[test]
fn pinned_tab_add_and_unknown_group_target_are_rejected() -> TestResult {
    reject_pinned_add()?;
    reject_unknown_group()
}

fn reject_pinned_add() -> TestResult {
    let mut case = pinned_case()?;
    assert_pin_was_set(&case);
    let tab = raw_target(&case, 0)?;
    let group = case.groups[0].clone();
    expect_rejected(
        &mut case,
        1,
        TabStripProposalOperation::MoveTabToGroup { tab, group },
        WorkspaceTabRejection::OperationNotOffered,
    )
}

fn reject_unknown_group() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let tab = raw_target(&case, 2)?;
    expect_rejected(
        &mut case,
        1,
        TabStripProposalOperation::MoveTabToGroup {
            tab,
            group: TabStripGroupTarget::from_opaque_bytes(b"unknown-group"),
        },
        WorkspaceTabRejection::UnknownTarget,
    )
}

#[test]
fn stale_group_membership_rejects_the_offered_occurrence_as_unknown() -> TestResult {
    reject_stale_occurrence()
}

fn reject_stale_occurrence() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let offered = raw_target(&case, 2)?;
    let path = raw_path(&case.owner.borrow(), 2)?
        .to_string_lossy()
        .into_owned();
    let mut groups = case.owner.borrow().context.groups.groups().to_vec();
    groups[0].members.push(path);
    case.owner.borrow_mut().context.groups = crate::TextTabGroups::new(groups);
    let group = case.groups[0].clone();
    expect_rejected(
        &mut case,
        1,
        TabStripProposalOperation::MoveTabToGroup {
            tab: offered,
            group,
        },
        WorkspaceTabRejection::UnknownTarget,
    )
}

fn pinned_case() -> TestResult<Case> {
    fixture::case_with_setup(Some(0), false, |owner| {
        owner.toggle_pin(2)?;
        Ok(())
    })
}

fn assert_pin_was_set(case: &Case) {
    assert_eq!(
        case.owner
            .borrow()
            .coordinator
            .registry_for_owner()
            .owner_tab_record(0)
            .map(|(_, path, pinned)| (path.to_owned(), pinned)),
        Some((case.files[2].clone(), true))
    );
}
