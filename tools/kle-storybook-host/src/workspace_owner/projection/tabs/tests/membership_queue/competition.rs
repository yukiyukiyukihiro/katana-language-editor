use super::*;

#[test]
fn addition_and_removal_compete_for_one_slot_without_applying_both() -> TestResult {
    for add_last in [false, true] {
        let mut case = Case::new(Some(0), false)?;
        let mut before = case.snapshot()?;
        queue_pair(&mut case, add_last)?;
        if add_last {
            before.pending_tab_group_add = Some(("g".into(), case.files[2].clone()));
        } else {
            before.pending_tab_group_removal = Some(case.files[0].clone());
        }
        assertions::assert_unchanged(&case, &before)?;
        case.advance_workspace_update()?;
        assert_groups(&case, add_last)?;
        assert_receipts(&case, add_last)?;
        assert_eq!(
            &case.snapshot()?.files[..case.files.len()],
            &before.files[..case.files.len()]
        );
    }
    Ok(())
}

fn queue_pair(case: &mut Case, add_last: bool) -> TestResult {
    let add = TabStripProposalOperation::MoveTabToGroup {
        tab: case.tabs[2].clone(),
        group: case.groups[0].clone(),
    };
    let remove = TabStripProposalOperation::RemoveFromGroup(case.tabs[0].clone());
    let pair = if add_last {
        [remove, add]
    } else {
        [add, remove]
    };
    for (nonce, operation) in [1, 2].into_iter().zip(pair) {
        case.accepted(nonce, operation)?;
    }
    Ok(())
}

fn assert_groups(case: &Case, add_last: bool) -> TestResult {
    let after = case.snapshot()?;
    if add_last {
        assert_eq!(after.groups.len(), 1);
        assert_eq!(after.groups[0].id, "g");
        assert_eq!(
            after.groups[0].members,
            [
                case.files[0].to_string_lossy().into_owned(),
                case.files[2].to_string_lossy().into_owned()
            ]
        );
    } else {
        assert!(after.groups.is_empty());
    }
    assert!(after.pending_tab_group_add.is_none());
    assert!(after.pending_tab_group_removal.is_none());
    Ok(())
}

fn assert_receipts(case: &Case, add_last: bool) -> TestResult {
    let valid = match case.log.drain().as_slice() {
        [
            WorkspaceTabOutcome::MembershipRemovalQueued(removed),
            WorkspaceTabOutcome::MembershipQueued { group, path },
            WorkspaceTabOutcome::Membership(_),
        ] => add_last && removed == &case.files[0] && group == "g" && path == &case.files[2],
        [
            WorkspaceTabOutcome::MembershipQueued { group, path },
            WorkspaceTabOutcome::MembershipRemovalQueued(removed),
            WorkspaceTabOutcome::Group(_),
        ] => !add_last && removed == &case.files[0] && group == "g" && path == &case.files[2],
        _ => false,
    };
    assert!(valid);
    Ok(())
}
