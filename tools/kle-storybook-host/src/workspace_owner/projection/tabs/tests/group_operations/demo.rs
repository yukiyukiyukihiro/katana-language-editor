use super::*;

pub(super) fn demo_opening_restriction_does_not_forbid_semantic_popup_operations() -> TestResult {
    for catalog_name_is_demo in [true, false] {
        assert_demo_group_can_be_ungrouped(catalog_name_is_demo)?;
    }
    Ok(())
}

fn assert_demo_group_can_be_ungrouped(catalog_name_is_demo: bool) -> TestResult {
    let mut case = demo_case(catalog_name_is_demo)?;
    let mut expected = case.snapshot()?;
    let document_bytes = expected.files[..case.files.len()].to_vec();
    case.accepted(
        1,
        TabStripProposalOperation::Ungroup(case.groups[0].clone()),
    )?;
    expected.pending_popup_action = Some(crate::GroupLifecycleAction::Ungroup {
        id: "ordinary-id".into(),
    });
    assertions::assert_unchanged(&case, &expected)?;
    case.advance_workspace_update()?;
    assert!(case.owner.borrow().view().groups.groups().is_empty());
    assert_eq!(case.owner.borrow().view().documents, expected.documents);
    assert_eq!(persisted_session(&case)?["groups"], serde_json::json!([]));
    assert_eq!(
        &case.snapshot()?.files[..case.files.len()],
        document_bytes.as_slice()
    );
    assert_logs(&case)
}

fn demo_case(catalog_name_is_demo: bool) -> TestResult<Case> {
    let initial_name = if catalog_name_is_demo {
        "demo"
    } else {
        "Group"
    };
    let case = fixture::case_with_group(Some(0), false, "ordinary-id", initial_name)?;
    if !catalog_name_is_demo {
        let mut groups = case.owner.borrow().context.groups.groups().to_vec();
        groups[0].name = "demo".into();
        case.owner.borrow_mut().context.groups = crate::TextTabGroups::new(groups);
    }

    Ok(case)
}

fn assert_logs(case: &Case) -> TestResult {
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::Ungroup { id: queued_id }),
        WorkspaceTabOutcome::Group(crate::WorkspaceOperation { outcome: Ok(_), .. })]
            if queued_id == "ordinary-id"
    ));
    Ok(())
}
