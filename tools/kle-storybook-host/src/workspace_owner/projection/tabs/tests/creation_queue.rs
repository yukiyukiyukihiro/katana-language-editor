use super::*;

fn queue_create(case: &mut Case) -> TestResult {
    case.accepted(
        1,
        TabStripProposalOperation::CreateGroup(case.tabs[0].clone()),
    )
}

#[test]
fn creation_is_deferred_and_consumed_once_without_repeating_save_or_rename_start() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let mut before = case.snapshot()?;
    before.pending_tab_group_creation = Some(case.files[0].clone());
    queue_create(&mut case)?;
    assertions::assert_unchanged(&case, &before)?;
    case.advance_workspace_update()?;
    assert_creation_receipts(&case)?;
    let after = case.snapshot()?;
    assert!(after.pending_tab_group_creation.is_none());
    assert!(
        !crate::WorkspaceLeaseProvider::new(Rc::clone(&case.owner)).advance_workspace_update()?
    );
    assert!(case.log.drain().is_empty());
    assertions::assert_unchanged(&case, &after)
}

fn assert_creation_receipts(case: &Case) -> TestResult {
    let records = case.log.drain();
    let [
        WorkspaceTabOutcome::CreationQueued(path),
        WorkspaceTabOutcome::Creation(operation),
    ] = records.as_slice()
    else {
        return Err("creation receipt pair missing".into());
    };
    assert_eq!(path, &case.files[0]);
    operation.binding_epoch?;
    let id = &operation.outcome.group_id;
    let owner = case.owner.borrow();
    assert_eq!(owner.pending_inline_rename_group(), Some(id.as_str()));
    assert_eq!(
        operation.outcome.inline_rename,
        crate::InlineRenameDelivery::Undelivered {
            group_id: id.clone()
        }
    );
    let groups = owner.view().groups;
    assert!(groups.groups().iter().any(|group| &group.id == id));
    Ok(())
}

#[test]
fn rejected_popup_and_group_only_consumer_preserve_creation_request() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    queue_create(&mut case)?;
    let before = case.snapshot()?;
    let action = crate::GroupLifecycleAction::ToggleCollapse { id: "g".into() };
    assert_eq!(
        case.owner
            .borrow_mut()
            .queue_group_popup_action(action.clone()),
        Err(crate::GroupPopupActionSelectionError(action))
    );
    assert!(
        case.owner
            .borrow_mut()
            .apply_pending_group_popup_action()?
            .is_none()
    );
    assertions::assert_unchanged(&case, &before)?;
    case.advance_workspace_update()?;
    assert_creation_receipts(&case)
}

#[test]
fn creation_and_selection_share_one_slot_without_creating_a_discarded_group() -> TestResult {
    for creation_last in [false, true] {
        let mut case = Case::new(Some(0), false)?;
        let mut before = case.snapshot()?;
        queue_pair(&mut case, creation_last)?;
        if creation_last {
            before.pending_tab_group_creation = Some(case.files[0].clone());
        } else {
            before.pending_tab_selection = Some(case.files[2].clone());
        }
        assertions::assert_unchanged(&case, &before)?;
        case.advance_workspace_update()?;
        assert_pair_result(&case, creation_last)?;
        if !creation_last {
            assert_eq!(case.snapshot()?.groups, before.groups);
        }
        assert_eq!(
            &case.snapshot()?.files[..case.files.len()],
            &before.files[..case.files.len()]
        );
    }
    Ok(())
}

fn queue_pair(case: &mut Case, creation_last: bool) -> TestResult {
    let creation = TabStripProposalOperation::CreateGroup(case.tabs[0].clone());
    let select = TabStripProposalOperation::SelectTab(case.tabs[2].clone());
    let pair = if creation_last {
        [select, creation]
    } else {
        [creation, select]
    };
    for (nonce, operation) in [1, 2].into_iter().zip(pair) {
        case.accepted(nonce, operation)?;
    }
    Ok(())
}

fn assert_pair_result(case: &Case, creation_last: bool) -> TestResult {
    let after = case.snapshot()?;
    assert_eq!(after.raw_active, Some(if creation_last { 0 } else { 2 }));
    assert_eq!(after.pending_inline_rename_group.is_some(), creation_last);
    assert!(after.pending_tab_group_creation.is_none());
    assert!(after.pending_tab_selection.is_none());
    let valid = match case.log.drain().as_slice() {
        [
            WorkspaceTabOutcome::SelectionQueued(selected),
            WorkspaceTabOutcome::CreationQueued(created),
            WorkspaceTabOutcome::Creation(operation),
        ] => {
            creation_last
                && selected == &case.files[2]
                && created == &case.files[0]
                && after.pending_inline_rename_group.as_ref() == Some(&operation.outcome.group_id)
        }
        [
            WorkspaceTabOutcome::CreationQueued(created),
            WorkspaceTabOutcome::SelectionQueued(selected),
            WorkspaceTabOutcome::Selection(_),
        ] => !creation_last && created == &case.files[0] && selected == &case.files[2],
        _ => false,
    };
    assert!(valid);
    Ok(())
}
