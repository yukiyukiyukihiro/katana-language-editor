use super::*;

#[test]
fn bulk_and_selection_share_one_slot_without_applying_the_replaced_candidate() -> TestResult {
    for bulk_last in [false, true] {
        let mut case = Case::new(Some(0), false)?;
        let mut before = case.snapshot()?;
        queue_pair(&mut case, bulk_last)?;
        if bulk_last {
            before.pending_tab_bulk_close = Some((Bulk::All, None));
        } else {
            before.pending_tab_selection = Some(case.files[2].clone());
        }
        assertions::assert_unchanged(&case, &before)?;
        case.advance_workspace_update()?;
        verify_result(&case, bulk_last)?;
    }
    Ok(())
}

fn queue_pair(case: &mut Case, bulk_last: bool) -> TestResult {
    let select = TabStripProposalOperation::SelectTab(case.tabs[2].clone());
    let bulk = TabStripProposalOperation::CloseAll;
    let pair = if bulk_last {
        [select, bulk]
    } else {
        [bulk, select]
    };
    for (nonce, operation) in [1, 2].into_iter().zip(pair) {
        case.accepted(nonce, operation)?;
    }
    Ok(())
}

fn verify_result(case: &Case, bulk_last: bool) -> TestResult {
    let records = case.log.drain();
    let owner = case.owner.borrow();
    let view = owner.view();
    if bulk_last {
        assert!(matches!(records.as_slice(),
            [WorkspaceTabOutcome::SelectionQueued(path), WorkspaceTabOutcome::BulkCloseQueued(Bulk::All),
             WorkspaceTabOutcome::Close(operation)] if path == &case.files[2]
                && operation.outcome.outcome == crate::WorkspaceCloseOutcome::BulkProcessed));
        assert!(view.documents.is_empty());
        assert_eq!(view.raw_active_index, None);
    } else {
        assert!(matches!(records.as_slice(),
            [WorkspaceTabOutcome::BulkCloseQueued(Bulk::All), WorkspaceTabOutcome::SelectionQueued(path),
             WorkspaceTabOutcome::Selection(operation)] if path == &case.files[2]
                && operation.binding_epoch.is_ok()));
        assert_eq!(view.documents.len(), 3);
        assert_eq!(view.raw_active_index, Some(2));
    }
    Ok(())
}

#[test]
fn rejected_popup_and_group_only_consumer_do_not_erase_the_bulk_candidate() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.accepted(1, TabStripProposalOperation::CloseAll)?;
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
    assert!(case.owner.borrow().view().documents.is_empty());
    Ok(())
}
