use super::*;

#[test]
fn next_uses_raw_order_not_group_view_or_collapsed_membership() -> TestResult {
    let mut case = case_with_collapsed_group()?;
    assert_next_selects_unloaded_raw_document(&mut case)?;
    assert!(case.owner.borrow().context.groups.groups()[0].collapsed);
    Ok(())
}

fn case_with_collapsed_group() -> TestResult<Case> {
    fixture::case_with_setup(Some(0), false, |owner| {
        owner.context.groups = crate::TextTabGroups::new(vec![crate::TextTabGroup {
            id: "g".into(),
            name: "Group".into(),
            color_hex: "#112233".into(),
            collapsed: true,
            members: group_members(owner)?,
        }]);
        Ok(())
    })
}

fn group_members(owner: &crate::WorkspaceAppOwner) -> TestResult<Vec<String>> {
    [
        (0, "first raw document missing"),
        (1, "unloaded raw document missing"),
    ]
    .into_iter()
    .map(|(index, error)| {
        Ok(owner
            .coordinator
            .registry_for_owner()
            .owner_tab_record(index)
            .ok_or(error)?
            .1
            .to_string_lossy()
            .into_owned())
    })
    .collect()
}

fn assert_next_selects_unloaded_raw_document(case: &mut Case) -> TestResult {
    assert_ne!(case.tabs[1], case.tabs[2]);
    case.accepted(1, TabStripProposalOperation::SelectNext)?;
    assert_eq!(case.owner.borrow().view().raw_active_index, Some(0));
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::SelectionQueued(_)]
    ));
    case.advance_workspace_update()?;
    assert_eq!(case.owner.borrow().view().raw_active_index, Some(1));
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::Selection(crate::WorkspaceOperation {
            outcome: crate::DocumentSelectionReport {
                outcome: crate::DocumentSelectionOutcome::RetainedUnloaded(_),
                ..
            },
            ..
        })]
    ));
    Ok(())
}
